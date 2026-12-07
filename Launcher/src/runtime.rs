use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex, mpsc::Sender},
    thread,
};

use anyhow::{Context, anyhow, bail};
use chrono::Local;
use reqwest::blocking::{Client, Response};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tracing::{debug, info, warn};
use zip::ZipArchive;

pub const NVIDIA_TAG: &str = env!("SIXSEVEN_NVIDIA_TAG");
pub const AMD_TAG: &str = env!("SIXSEVEN_AMD_TAG");
const NVIDIA_EXE: &[u8] = include_bytes!(env!("SIXSEVEN_NVIDIA_BIN"));
const AMD_EXE: &[u8] = include_bytes!(env!("SIXSEVEN_AMD_BIN"));
const GITHUB_USER_AGENT: &str = "Six-Seven-Launcher/4.00";
const MAX_UNPACKED_BYTES: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gpu {
    Nvidia,
    Amd,
}

impl Gpu {
    pub fn label(self) -> &'static str {
        match self {
            Self::Nvidia => "NVIDIA · LARP",
            Self::Amd => "AMD · LARP-AMD",
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::Nvidia => NVIDIA_TAG,
            Self::Amd => AMD_TAG,
        }
    }

    fn repository(self) -> &'static str {
        match self {
            Self::Nvidia => "gamingwithhomie/larp",
            Self::Amd => "iceboerg00/larp-amd",
        }
    }

    fn embedded_exe(self) -> &'static [u8] {
        match self {
            Self::Nvidia => NVIDIA_EXE,
            Self::Amd => AMD_EXE,
        }
    }

    fn runtime_asset_matches(self, name: &str) -> bool {
        let name = name.to_ascii_lowercase();
        if !name.ends_with(".zip") || name.contains("source code") || name.contains("update") {
            return false;
        }
        match self {
            Self::Nvidia => {
                name.contains("windows") && name.contains("full") && !name.contains("amd")
            }
            Self::Amd => name.contains("larp-amd") || name.contains("amd-fix"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsoleProfile {
    SeriesS,
    #[default]
    SeriesX,
}

impl ConsoleProfile {
    pub fn as_arg(self) -> &'static str {
        match self {
            Self::SeriesS => "series-s",
            Self::SeriesX => "series-x",
        }
    }
}

const AMD_DEFAULT_OPTIONS: &str = r#"frame_rate = default
stream_budget = default
wave_lanes = default
darner_mouse = default
fsr_fg_version = default
gpu_debug = on
heap_first_lane = default
pipeline_wait = full
cpu_cores = fast
compile_threads = default
leave_out = none
fg_hudless = off
heap_nonuniform = default
no_live_quads = default
amd_leave_out = default
defer_discards = off
pipeline_hold = all
fg_proxy = off
antilag2 = menu
xess_fg = 2
game_taa = auto
"#;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub game_exe: Option<PathBuf>,
    pub console: ConsoleProfile,
    pub last_gpu: Option<Gpu>,
    pub amd_rx6000_fix: bool,
    pub nvidia_heap_fix: bool,
    pub nvidia_heap_mb: u32,
    pub nvidia_frame_rate: String,
    pub nvidia_stream_budget: String,
    pub amd_options_ini: String,
    pub amd_settings_ini: String,
    pub amd_bindings_ini: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            game_exe: None,
            console: ConsoleProfile::default(),
            last_gpu: None,
            amd_rx6000_fix: true,
            nvidia_heap_fix: true,
            nvidia_heap_mb: 2048,
            nvidia_frame_rate: "60".into(),
            nvidia_stream_budget: "default".into(),
            amd_options_ini: AMD_DEFAULT_OPTIONS.to_owned(),
            amd_settings_ini: String::new(),
            amd_bindings_ini: String::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub root: PathBuf,
    pub logs: PathBuf,
}

impl AppPaths {
    pub fn discover() -> anyhow::Result<Self> {
        let local = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .ok_or_else(|| anyhow!("Windows did not provide LOCALAPPDATA."))?;
        let root = local.join("Six-Seven Launcher");
        let logs = root.join("logs");
        fs::create_dir_all(&root).with_context(|| format!("create {}", root.display()))?;
        fs::create_dir_all(&logs).with_context(|| format!("create {}", logs.display()))?;
        for gpu in [Gpu::Nvidia, Gpu::Amd] {
            let profile = root.join(gpu_folder(gpu));
            fs::create_dir_all(&profile)?;
            let legacy = root.join(legacy_gpu_folder(gpu));
            if legacy.is_dir() {
                merge_directory(&legacy, &profile)?;
            }
        }
        Ok(Self { root, logs })
    }

    pub fn profile(&self, gpu: Gpu) -> PathBuf {
        self.root.join(gpu_folder(gpu))
    }

    pub fn settings_file(&self) -> PathBuf {
        self.root.join("settings.json")
    }
}

fn gpu_folder(gpu: Gpu) -> &'static str {
    match gpu {
        Gpu::Nvidia => "Larp",
        Gpu::Amd => "Larp-AMD",
    }
}

fn legacy_gpu_folder(gpu: Gpu) -> &'static str {
    match gpu {
        Gpu::Nvidia => "NVIDIA",
        Gpu::Amd => "AMD",
    }
}

fn merge_directory(source: &Path, destination: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source).with_context(|| format!("read {}", source.display()))? {
        let entry = entry?;
        let from = entry.path();
        let to = destination.join(entry.file_name());
        if from.is_dir() {
            merge_directory(&from, &to)?;
        } else if !to.exists() {
            fs::copy(&from, &to)
                .with_context(|| format!("migrate {} to {}", from.display(), to.display()))?;
        }
    }
    Ok(())
}

pub fn hydrate_profile_configs(paths: &AppPaths, settings: &mut Settings) {
    let profile = paths.profile(Gpu::Amd);
    for (name, value) in [
        ("options.ini", &mut settings.amd_options_ini),
        (
            "data\\7952987A\\settings.ini",
            &mut settings.amd_settings_ini,
        ),
        ("bindings.ini", &mut settings.amd_bindings_ini),
    ] {
        let file = profile.join(name);
        if let Ok(text) = fs::read_to_string(&file) {
            *value = text;
            info!(path = %file.display(), "loaded AMD profile configuration into launcher editor");
        }
    }
}
pub fn load_settings(paths: &AppPaths) -> Settings {
    let file = paths.settings_file();
    match fs::read(&file) {
        Ok(bytes) => match serde_json::from_slice::<Settings>(&bytes) {
            Ok(settings) => {
                info!(path = %file.display(), "saved launcher settings loaded");
                settings
            }
            Err(error) => {
                warn!(path = %file.display(), %error, "settings file is invalid; defaults loaded");
                Settings::default()
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            info!(path = %file.display(), "no saved settings yet");
            Settings::default()
        }
        Err(error) => {
            warn!(path = %file.display(), %error, "settings file could not be read; defaults loaded");
            Settings::default()
        }
    }
}

pub fn save_settings(paths: &AppPaths, settings: &Settings) -> anyhow::Result<()> {
    let file = paths.settings_file();
    let bytes = serde_json::to_vec_pretty(settings)?;
    fs::write(&file, bytes).with_context(|| format!("write {}", file.display()))?;
    info!(path = %file.display(), "launcher settings saved");
    Ok(())
}

#[derive(Debug)]
pub enum UiEvent {
    Status(String),
    Progress(f32),
    Log(String),
    Finished {
        gpu: Gpu,
        result: Result<(), String>,
    },
}

pub fn launch(
    paths: AppPaths,
    game_exe: PathBuf,
    gpu: Gpu,
    console: ConsoleProfile,
    settings: Settings,
    events: Sender<UiEvent>,
) -> anyhow::Result<()> {
    if !game_exe.is_file() {
        bail!(
            "The saved game executable is missing: {}",
            game_exe.display()
        );
    }
    if game_exe
        .extension()
        .is_none_or(|ext| !ext.eq_ignore_ascii_case("exe"))
    {
        bail!("Choose a Windows .exe file.");
    }

    let profile = paths.profile(gpu);
    let bin = profile.join("bin");
    fs::create_dir_all(&bin)?;
    fs::create_dir_all(profile.join("cache"))?;
    fs::create_dir_all(profile.join("data"))?;
    fs::create_dir_all(profile.join("logs"))?;

    if gpu == Gpu::Nvidia {
        write_nvidia_launch_options(&profile, &settings)?;
    }

    let larp_exe = bin.join("larp.exe");
    install_compiled_engine(gpu, &larp_exe)?;
    install_runtime_package(&profile, gpu, &events)?;
    if gpu == Gpu::Amd {
        write_profile_config(&profile.join("options.ini"), &settings.amd_options_ini)?;
        write_profile_config(
            &profile.join("data").join("7952987A").join("settings.ini"),
            &settings.amd_settings_ini,
        )?;
        write_profile_config(&profile.join("bindings.ini"), &settings.amd_bindings_ini)?;
    }

    if gpu == Gpu::Nvidia && settings.nvidia_heap_fix {
        ensure_nvidia_heap_fix(&profile, &larp_exe, &game_exe, settings.nvidia_heap_mb)?;
    }

    let mut command = Command::new(&larp_exe);
    command
        .arg("run")
        .arg(&game_exe)
        .arg("--execute")
        .arg("--console")
        .arg(console.as_arg())
        .current_dir(&profile)
        .env("LARP_GAME_DIR", game_exe.parent().unwrap_or(Path::new(".")))
        .env("LARP_CACHE_DIR", profile.join("cache"))
        .env("LARP_DATA_DIR", profile.join("data"))
        .env("LARP_DLSS_PATH", bin.join("dlss"))
        .env("LARP_FSR_PATH", bin.join("fsr"))
        .env("LARP_SHADER_REPLACE", bin.join("shader-replace"))
        .env("LARP_SDL_PATH", &bin)
        .env("LARP_LOG", "info")
        .env("RUST_LOG", "info")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if gpu == Gpu::Amd {
        if settings.amd_rx6000_fix {
            command.env_remove("LARP_HEAP_FIRST_LANE");
            info!("AMD RX 6000 fix set to Auto (LARP enables it on detected RX 6000 cards)");
        } else {
            command.env("LARP_HEAP_FIRST_LANE", "0");
            info!("AMD RX 6000 fix explicitly disabled by launcher setting");
        }
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW; child output is captured below.
    }

    command.env_remove("LARP_FRAME_RATE");
    let (frame_rate, stream_budget) = if gpu == Gpu::Nvidia {
        (
            settings.nvidia_frame_rate.clone(),
            settings.nvidia_stream_budget.trim().to_owned(),
        )
    } else {
        let options = fs::read_to_string(profile.join("options.ini")).unwrap_or_default();
        (
            ini_value(&options, "frame_rate").unwrap_or_else(|| "default".into()),
            ini_value(&options, "stream_budget").unwrap_or_else(|| "default".into()),
        )
    };
    if frame_rate != "default" {
        command.env("LARP_FRAME_RATE", &frame_rate);
    }
    if stream_budget != "default" {
        if !stream_budget.bytes().all(|b| b.is_ascii_digit()) {
            bail!("Stream budget must be default or a numeric MB value.");
        }
        command.arg("--stream-budget").arg(&stream_budget);
    }
    let rendered_args = format!(
        "run \"{}\" --execute --console {}",
        game_exe.display(),
        console.as_arg()
    );
    info!(
        gpu = gpu.label(),
        tag = gpu.tag(),
        exe = %larp_exe.display(),
        game = %game_exe.display(),
        profile = %profile.display(),
        args = %rendered_args,
        frame_rate = %frame_rate,
        stream_budget = %stream_budget,
        "starting selected LARP build"
    );
    send(
        &events,
        UiEvent::Status(format!("Starting {}…", gpu.label())),
    );

    let mut child = command
        .spawn()
        .with_context(|| format!("start {}", larp_exe.display()))?;
    info!(pid = child.id(), "LARP process started");
    send(
        &events,
        UiEvent::Log(format!("LARP process started (PID {}).", child.id())),
    );

    let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let run_log = profile.join("logs").join(format!("run-{stamp}.log"));
    let output_file = Arc::new(Mutex::new(
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&run_log)?,
    ));
    info!(path = %run_log.display(), "created child process log");

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let stdout_task =
        stdout.map(|stream| capture_stream(stream, "stdout", output_file.clone(), events.clone()));
    let stderr_task =
        stderr.map(|stream| capture_stream(stream, "stderr", output_file.clone(), events.clone()));
    let status = child.wait().context("wait for LARP process")?;
    if let Some(task) = stdout_task {
        let _ = task.join();
    }
    if let Some(task) = stderr_task {
        let _ = task.join();
    }

    info!(
        gpu = gpu.label(),
        code = ?status.code(),
        success = status.success(),
        "LARP process exited"
    );
    if status.success() {
        send(&events, UiEvent::Status("LARP closed normally.".to_owned()));
        Ok(())
    } else {
        bail!("LARP exited with {}. See {}", status, run_log.display());
    }
}

fn capture_stream<R: Read + Send + 'static>(
    stream: R,
    label: &'static str,
    file: Arc<Mutex<File>>,
    events: Sender<UiEvent>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        use std::io::{BufRead, BufReader};
        for line in BufReader::new(stream).lines() {
            match line {
                Ok(line) => {
                    info!(stream = label, "{line}");
                    if let Ok(mut output) = file.lock() {
                        let _ = writeln!(output, "[{label}] {line}");
                        let _ = output.flush();
                    }
                    send(&events, UiEvent::Log(format!("[{label}] {line}")));
                }
                Err(error) => {
                    warn!(stream = label, %error, "could not read LARP output");
                    break;
                }
            }
        }
    })
}

fn ini_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let line = line.split([';', '#']).next()?.trim();
        let (name, value) = line.split_once('=')?;
        name.trim()
            .eq_ignore_ascii_case(key)
            .then(|| value.trim().to_owned())
    })
}
pub fn save_profile_configs(paths: &AppPaths, settings: &Settings) -> anyhow::Result<()> {
    let profile = paths.profile(Gpu::Amd);
    write_profile_config(&profile.join("options.ini"), &settings.amd_options_ini)?;
    write_profile_config(
        &profile.join("data").join("7952987A").join("settings.ini"),
        &settings.amd_settings_ini,
    )?;
    write_profile_config(&profile.join("bindings.ini"), &settings.amd_bindings_ini)?;
    Ok(())
}

fn ensure_nvidia_heap_fix(
    profile: &Path,
    larp_exe: &Path,
    game_exe: &Path,
    mb: u32,
) -> anyhow::Result<()> {
    let game_name = game_exe.file_name().unwrap_or_default().to_string_lossy();
    let expected = format!("{mb} MiB\n{game_name}\n");
    let marker = profile.join("nvidia-shader-heap.txt");
    if fs::read_to_string(&marker).is_ok_and(|saved| saved == expected) {
        info!(mb, game = %game_name, "NVIDIA shader heap profile already matches saved launcher option");
        return Ok(());
    }
    info!(mb, game = %game_name, "applying NVIDIA shader heap driver profile through LARP nv-profile");
    apply_nvidia_heap_fix(larp_exe, game_exe, mb)?;
    fs::write(&marker, expected)?;
    Ok(())
}
fn write_profile_config(path: &Path, text: &str) -> anyhow::Result<()> {
    if text.trim().is_empty() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)
        .with_context(|| format!("write profile configuration {}", path.display()))?;
    info!(path = %path.display(), bytes = text.len(), "saved platform configuration from launcher");
    Ok(())
}

fn write_nvidia_launch_options(profile: &Path, settings: &Settings) -> anyhow::Result<()> {
    let frame_rate = settings.nvidia_frame_rate.as_str();
    if !matches!(frame_rate, "30" | "40" | "60") {
        bail!("NVIDIA frame rate must be 30, 40 or 60.");
    }
    let budget = settings.nvidia_stream_budget.trim();
    if budget != "default" && (budget.is_empty() || !budget.bytes().all(|b| b.is_ascii_digit())) {
        bail!("NVIDIA stream budget must be default or a numeric MB value.");
    }
    let options = format!("frame_rate = {frame_rate}\nstream_budget = {budget}\n");
    fs::write(profile.join("options.ini"), options)?;
    Ok(())
}
fn install_compiled_engine(gpu: Gpu, destination: &Path) -> anyhow::Result<()> {
    let bytes = gpu.embedded_exe();
    let already_current = fs::read(destination)
        .map(|current| Sha256::digest(current) == Sha256::digest(bytes))
        .unwrap_or(false);
    if already_current {
        debug!(gpu = gpu.label(), path = %destination.display(), "embedded source-built larp.exe already installed");
        return Ok(());
    }
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = destination.with_extension("exe.pending");
    fs::write(&temporary, bytes).with_context(|| format!("write {}", temporary.display()))?;
    if destination.exists() {
        fs::remove_file(destination)
            .with_context(|| format!("replace {}", destination.display()))?;
    }
    fs::rename(&temporary, destination)
        .with_context(|| format!("install {}", destination.display()))?;
    info!(gpu = gpu.label(), path = %destination.display(), bytes = bytes.len(), "installed source-built LARP executable");
    Ok(())
}

fn install_runtime_package(
    profile: &Path,
    gpu: Gpu,
    events: &Sender<UiEvent>,
) -> anyhow::Result<()> {
    let marker_path = profile.join("runtime-source.txt");
    let installed_tag = fs::read_to_string(&marker_path).unwrap_or_default();
    let gaps = dependency_gaps(profile);
    info!(gpu = gpu.label(), tag = gpu.tag(), missing = ?gaps, "FSR/DLSS dependency validation");
    if gaps.is_empty() && installed_tag.trim() == gpu.tag() {
        send(
            events,
            UiEvent::Status("FSR and DLSS files are ready.".to_owned()),
        );
        return Ok(());
    }

    send(
        events,
        UiEvent::Status("Checking GitHub for the matching FSR/DLSS runtime package…".to_owned()),
    );
    let staging = profile.join("runtime-install-staging");
    if staging.exists() {
        fs::remove_dir_all(&staging).with_context(|| format!("clear {}", staging.display()))?;
    }
    let unpacked = staging.join("unpacked");
    fs::create_dir_all(&unpacked)?;

    let client = Client::builder()
        .user_agent(GITHUB_USER_AGENT)
        .timeout(std::time::Duration::from_secs(180))
        .build()?;
    let release = fetch_release(&client, gpu)?;
    let asset = release
        .assets
        .iter()
        .find(|asset| gpu.runtime_asset_matches(&asset.name))
        .ok_or_else(|| {
            anyhow!(
                "GitHub release {} has no matching FULL runtime ZIP asset.",
                release.tag_name
            )
        })?;
    let expected_hash = release_asset_hash(&release, asset).ok_or_else(|| {
        anyhow!(
            "GitHub release {} does not publish a SHA-256 for {}.",
            release.tag_name,
            asset.name
        )
    })?;
    info!(
        gpu = gpu.label(),
        tag = %release.tag_name,
        asset = %asset.name,
        size = asset.size,
        sha256 = %expected_hash,
        "selected official GitHub runtime asset"
    );
    send(
        events,
        UiEvent::Status(format!(
            "Downloading {} runtime files from GitHub…",
            gpu.label()
        )),
    );
    let archive_path = staging.join(&asset.name);
    download_and_verify(&client, asset, &expected_hash, &archive_path, events)?;

    send(
        events,
        UiEvent::Status("Installing verified FSR, DLSS and shader runtime files…".to_owned()),
    );
    let extracted = extract_runtime_files(&archive_path, &unpacked)?;
    info!(
        gpu = gpu.label(),
        extracted_files = extracted,
        "extracted supported runtime files from release ZIP"
    );
    if !unpacked.join("bin").join("SDL3.dll").is_file() {
        install_sdl_runtime(&client, &staging, &unpacked, events)?;
    }
    let staged_gaps = dependency_gaps(&unpacked);
    if !staged_gaps.is_empty() {
        bail!(
            "The official runtime ZIP is missing required files: {}",
            staged_gaps.join(", ")
        );
    }

    let target_bin = profile.join("bin");
    fs::create_dir_all(&target_bin)?;
    for folder in ["dlss", "fsr", "shader-replace", "D3D12", "streamline"] {
        let source = unpacked.join("bin").join(folder);
        if source.is_dir() {
            replace_directory(&source, &target_bin.join(folder))?;
            info!(gpu = gpu.label(), folder, "installed runtime directory");
        }
    }
    for file in ["SDL3.dll"] {
        let source = unpacked.join("bin").join(file);
        if source.is_file() {
            fs::copy(&source, target_bin.join(file))?;
            info!(gpu = gpu.label(), file, "installed runtime file");
        }
    }
    for file in ["options.ini", "controls.example.ini"] {
        let source = unpacked.join(file);
        let destination = profile.join(file);
        if source.is_file() && !destination.exists() {
            fs::copy(&source, &destination)?;
            info!(gpu = gpu.label(), file, "installed default configuration");
        } else if source.is_file() {
            info!(
                gpu = gpu.label(),
                file, "preserved existing user configuration"
            );
        }
    }

    let final_gaps = dependency_gaps(profile);
    if !final_gaps.is_empty() {
        bail!(
            "Runtime installation did not satisfy requirements: {}",
            final_gaps.join(", ")
        );
    }
    fs::write(
        &marker_path,
        format!("{}\n{}\n{}\n", gpu.tag(), asset.name, expected_hash),
    )?;
    fs::remove_dir_all(&staging).with_context(|| format!("remove {}", staging.display()))?;
    info!(
        gpu = gpu.label(),
        tag = gpu.tag(),
        "runtime dependency installation complete"
    );
    send(
        events,
        UiEvent::Log("FSR, DLSS, Agility and shader replacement files are ready.".to_owned()),
    );
    Ok(())
}

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    body: Option<String>,
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
    size: u64,
    digest: Option<String>,
}

fn fetch_release(client: &Client, gpu: Gpu) -> anyhow::Result<Release> {
    let url = format!(
        "https://api.github.com/repos/{}/releases/tags/{}",
        gpu.repository(),
        gpu.tag()
    );
    info!(gpu = gpu.label(), tag = gpu.tag(), %url, "querying GitHub release metadata");
    let response = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .context("request GitHub release metadata")?;
    let status = response.status();
    let response = response
        .error_for_status()
        .with_context(|| format!("GitHub release API returned {status}"))?;
    let release: Release = response.json().context("parse GitHub release metadata")?;
    if release.tag_name != gpu.tag() {
        bail!(
            "GitHub returned {} but this launcher was built for {}.",
            release.tag_name,
            gpu.tag()
        );
    }
    info!(gpu = gpu.label(), tag = %release.tag_name, assets = release.assets.len(), "release metadata received");
    Ok(release)
}

fn install_sdl_runtime(
    client: &Client,
    staging: &Path,
    unpacked: &Path,
    events: &Sender<UiEvent>,
) -> anyhow::Result<()> {
    let url = "https://api.github.com/repos/libsdl-org/SDL/releases/latest";
    info!(%url, "querying official SDL GitHub release for missing SDL3.dll");
    let response = client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .context("request latest SDL release metadata")?
        .error_for_status()
        .context("latest SDL release API returned an error")?;
    let release: Release = response
        .json()
        .context("parse latest SDL release metadata")?;
    let asset = release
        .assets
        .iter()
        .find(|asset| {
            let name = asset.name.to_ascii_lowercase();
            name.starts_with("sdl3-") && name.ends_with("-win32-x64.zip")
        })
        .ok_or_else(|| {
            anyhow!(
                "Official SDL release {} has no Windows x64 ZIP asset.",
                release.tag_name
            )
        })?;
    let expected_hash = release_asset_hash(&release, asset).ok_or_else(|| {
        anyhow!(
            "Official SDL release {} does not publish a SHA-256 for {}.",
            release.tag_name,
            asset.name
        )
    })?;
    let sdl_staging = staging.join("sdl");
    fs::create_dir_all(&sdl_staging)?;
    let archive_path = sdl_staging.join(&asset.name);
    info!(tag = %release.tag_name, asset = %asset.name, sha256 = %expected_hash, "selected official SDL Windows x64 runtime");
    send(
        events,
        UiEvent::Status(format!(
            "Downloading SDL3 from official GitHub release {}…",
            release.tag_name
        )),
    );
    download_and_verify(client, asset, &expected_hash, &archive_path, events)?;
    let extracted = extract_runtime_files(&archive_path, unpacked)?;
    if !unpacked.join("bin").join("SDL3.dll").is_file() {
        bail!(
            "Official SDL release {} did not contain SDL3.dll in its Windows x64 package.",
            release.tag_name
        );
    }
    info!(tag = %release.tag_name, extracted, "installed SDL3.dll from official SDL release");
    Ok(())
}

fn release_asset_hash(release: &Release, asset: &ReleaseAsset) -> Option<String> {
    if let Some(digest) = asset
        .digest
        .as_deref()
        .and_then(|value| value.strip_prefix("sha256:"))
    {
        if is_sha256(digest) {
            return Some(digest.to_ascii_lowercase());
        }
    }
    let body = release.body.as_deref()?;
    let asset_name = asset.name.to_ascii_lowercase();
    for line in body.lines() {
        if line.to_ascii_lowercase().contains(&asset_name) {
            if let Some(hash) = first_sha256(line) {
                return Some(hash);
            }
        }
    }
    if let Some(start) = body.to_ascii_lowercase().find("sha-256 of the zip") {
        if let Some(hash) = first_sha256(&body[start..]) {
            return Some(hash);
        }
    }
    None
}

fn first_sha256(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    if bytes.len() < 64 {
        return None;
    }
    for start in 0..=bytes.len() - 64 {
        let slice = &bytes[start..start + 64];
        if slice.iter().all(u8::is_ascii_hexdigit) {
            return std::str::from_utf8(slice).ok().map(str::to_ascii_lowercase);
        }
    }
    None
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn download_and_verify(
    client: &Client,
    asset: &ReleaseAsset,
    expected_hash: &str,
    destination: &Path,
    events: &Sender<UiEvent>,
) -> anyhow::Result<()> {
    let url = reqwest::Url::parse(&asset.browser_download_url)?;
    if url.scheme() != "https" || url.host_str() != Some("github.com") {
        bail!(
            "Refusing non-GitHub runtime URL: {}",
            asset.browser_download_url
        );
    }
    info!(asset = %asset.name, size = asset.size, url = %url, "starting runtime download");
    let response = client
        .get(url)
        .send()
        .context("download GitHub release asset")?;
    let final_host = response
        .url()
        .host_str()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !(final_host == "github.com" || final_host.ends_with(".githubusercontent.com")) {
        bail!("GitHub download redirected to an unexpected host: {final_host}");
    }
    let status = response.status();
    let mut response: Response = response
        .error_for_status()
        .with_context(|| format!("runtime download returned {status}"))?;
    let total = response.content_length().unwrap_or(asset.size).max(1);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = destination.with_extension("zip.part");
    let mut file = File::create(&temporary)?;
    let mut digest = Sha256::new();
    let mut copied = 0u64;
    let mut buffer = [0u8; 128 * 1024];
    let mut next_log = 16 * 1024 * 1024u64;
    loop {
        let read = response
            .read(&mut buffer)
            .context("read GitHub asset body")?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])?;
        digest.update(&buffer[..read]);
        copied += read as u64;
        let percent = (copied as f64 / total as f64).min(1.0) as f32;
        send(events, UiEvent::Progress(percent));
        if copied >= next_log {
            info!(asset = %asset.name, downloaded_bytes = copied, expected_bytes = total, "runtime download progress");
            next_log += 16 * 1024 * 1024;
        }
    }
    file.flush()?;
    let actual_hash = hex::encode(digest.finalize());
    if !actual_hash.eq_ignore_ascii_case(expected_hash) {
        let _ = fs::remove_file(&temporary);
        bail!(
            "SHA-256 verification failed for {} (expected {}, got {}).",
            asset.name,
            expected_hash,
            actual_hash
        );
    }
    fs::rename(&temporary, destination)
        .with_context(|| format!("finalize {}", destination.display()))?;
    info!(asset = %asset.name, downloaded_bytes = copied, sha256 = %actual_hash, "runtime package downloaded and verified");
    send(events, UiEvent::Progress(1.0));
    Ok(())
}

fn extract_runtime_files(archive_path: &Path, destination: &Path) -> anyhow::Result<usize> {
    let file =
        File::open(archive_path).with_context(|| format!("open {}", archive_path.display()))?;
    let mut archive = ZipArchive::new(file).context("open release ZIP")?;
    if archive.len() > 50_000 {
        bail!("The runtime ZIP has an unexpected number of entries.");
    }
    let mut written_bytes = 0u64;
    let mut extracted = 0usize;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).context("read ZIP entry")?;
        let raw_name = entry.name().replace('\\', "/");
        if entry
            .unix_mode()
            .is_some_and(|mode| mode & 0xF000 == 0xA000)
        {
            warn!(entry = %raw_name, "skipped symlink in runtime ZIP");
            continue;
        }
        let Some(relative) = runtime_relative_path(&raw_name) else {
            continue;
        };
        if raw_name.split('/').any(|part| part == ".." || part == ".") {
            bail!("Unsafe path in runtime ZIP: {raw_name}");
        }
        let path = destination.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&path)?;
            continue;
        }
        written_bytes = written_bytes.saturating_add(entry.size());
        if written_bytes > MAX_UNPACKED_BYTES {
            bail!("Runtime ZIP exceeds the 2 GiB extraction safety limit.");
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut output =
            File::create(&path).with_context(|| format!("create {}", path.display()))?;
        std::io::copy(&mut entry, &mut output)
            .with_context(|| format!("extract {}", path.display()))?;
        output.flush()?;
        debug!(entry = %raw_name, bytes = entry.size(), "extracted allowed runtime file");
        extracted += 1;
    }
    info!(
        extracted,
        bytes = written_bytes,
        "runtime ZIP extraction completed"
    );
    Ok(extracted)
}

fn runtime_relative_path(name: &str) -> Option<PathBuf> {
    let parts: Vec<&str> = name.split('/').filter(|part| !part.is_empty()).collect();
    let bin_index = parts
        .iter()
        .position(|part| part.eq_ignore_ascii_case("bin"));
    if let Some(index) = bin_index {
        let tail = &parts[index + 1..];
        if tail.is_empty() {
            return None;
        }
        let top = tail[0];
        let allowed = ["dlss", "fsr", "shader-replace", "D3D12", "streamline"]
            .iter()
            .any(|allowed| top.eq_ignore_ascii_case(allowed));
        if allowed {
            return Some(parts[index..].iter().collect::<PathBuf>());
        }
        if top.eq_ignore_ascii_case("SDL3.dll") {
            return Some(PathBuf::from("bin").join("SDL3.dll"));
        }
    }
    let file = parts.last()?.to_ascii_lowercase();
    if file == "sdl3.dll" {
        return Some(PathBuf::from("bin").join("SDL3.dll"));
    }
    if file == "options.ini" || file == "controls.example.ini" {
        return Some(PathBuf::from(file));
    }
    None
}

fn dependency_gaps(profile: &Path) -> Vec<String> {
    let bin = profile.join("bin");
    let mut gaps = Vec::new();
    for name in [
        "amd_fidelityfx_loader_dx12.dll",
        "amd_fidelityfx_upscaler_dx12.dll",
        "amd_fidelityfx_framegeneration_dx12.dll",
    ] {
        if !bin.join("fsr").join(name).is_file() {
            gaps.push(format!("bin/fsr/{name}"));
        }
    }
    if !bin.join("dlss").is_dir() || !folder_has_file(&bin.join("dlss")) {
        gaps.push("bin/dlss (DLSS model files)".to_owned());
    }
    if !bin.join("D3D12").join("D3D12Core.dll").is_file() {
        gaps.push("bin/D3D12/D3D12Core.dll".to_owned());
    }
    if !bin.join("D3D12").join("d3d12SDKLayers.dll").is_file() {
        gaps.push("bin/D3D12/d3d12SDKLayers.dll".to_owned());
    }
    if !bin.join("SDL3.dll").is_file() {
        gaps.push("bin/SDL3.dll".to_owned());
    }
    if !folder_has_extension(&bin.join("shader-replace"), "dxil") {
        gaps.push("bin/shader-replace/*.dxil".to_owned());
    }
    gaps
}

fn folder_has_file(folder: &Path) -> bool {
    fs::read_dir(folder)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            let path = entry.path();
            path.is_file() || (path.is_dir() && folder_has_file(&path))
        })
}

fn folder_has_extension(folder: &Path, extension: &str) -> bool {
    fs::read_dir(folder)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            let path = entry.path();
            path.extension()
                .is_some_and(|value| value.eq_ignore_ascii_case(extension))
                || (path.is_dir() && folder_has_extension(&path, extension))
        })
}

fn replace_directory(source: &Path, destination: &Path) -> anyhow::Result<()> {
    if destination.exists() {
        fs::remove_dir_all(destination)
            .with_context(|| format!("replace {}", destination.display()))?;
    }
    copy_directory(source, destination)
}

fn copy_directory(source: &Path, destination: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source).with_context(|| format!("read {}", source.display()))? {
        let entry = entry?;
        let from = entry.path();
        let to = destination.join(entry.file_name());
        if from.is_dir() {
            copy_directory(&from, &to)?;
        } else {
            fs::copy(&from, &to).with_context(|| format!("copy {}", from.display()))?;
        }
    }
    Ok(())
}

#[cfg(windows)]
fn apply_nvidia_heap_fix(larp_exe: &Path, game_exe: &Path, mb: u32) -> anyhow::Result<()> {
    if !matches!(mb, 1024 | 2048) {
        bail!("The NVIDIA shader heap size must be 1024 or 2048 MiB.");
    }
    use std::os::windows::ffi::OsStrExt;
    let game_name = game_exe
        .file_name()
        .ok_or_else(|| anyhow!("The selected game executable has no file name."))?
        .to_string_lossy();
    let parameters = format!("nv-profile --mb {mb} --exe \"{game_name}\"");
    let wide = |text: &std::ffi::OsStr| text.encode_wide().chain([0]).collect::<Vec<u16>>();
    let verb: Vec<u16> = "runas\0".encode_utf16().collect();
    let file = wide(larp_exe.as_os_str());
    let params: Vec<u16> = parameters.encode_utf16().chain([0]).collect();
    let mut info = ShellExecuteInfoW {
        cb_size: std::mem::size_of::<ShellExecuteInfoW>() as u32,
        f_mask: 0x0000_0040, // SEE_MASK_NOCLOSEPROCESS
        hwnd: std::ptr::null_mut(),
        verb: verb.as_ptr(),
        file: file.as_ptr(),
        parameters: params.as_ptr(),
        directory: std::ptr::null(),
        show: 0,
        h_inst_app: std::ptr::null_mut(),
        id_list: std::ptr::null_mut(),
        class: std::ptr::null(),
        hkey_class: std::ptr::null_mut(),
        hot_key: 0,
        icon_or_monitor: std::ptr::null_mut(),
        process: std::ptr::null_mut(),
    };
    // SAFETY: all string buffers remain alive through ShellExecuteExW; the returned process handle
    // is waited on and closed before this function returns.
    let launched = unsafe { ShellExecuteExW(&mut info) };
    if launched == 0 {
        return Err(std::io::Error::last_os_error())
            .context("request administrator access for NVIDIA heap profile");
    }
    if info.process.is_null() {
        bail!("Windows did not return the elevated LARP process handle.");
    }
    unsafe {
        WaitForSingleObject(info.process, u32::MAX);
        let mut exit_code = 1u32;
        let got_code = GetExitCodeProcess(info.process, &mut exit_code);
        CloseHandle(info.process);
        if got_code == 0 {
            return Err(std::io::Error::last_os_error())
                .context("read NVIDIA profile command result");
        }
        if exit_code != 0 {
            bail!(
                "LARP could not apply the NVIDIA shader heap profile (exit code {exit_code}). Check the launcher log."
            );
        }
    }
    info!(
        mb,
        "NVIDIA shader heap profile applied through elevated LARP nv-profile command"
    );
    Ok(())
}

#[cfg(not(windows))]
fn apply_nvidia_heap_fix(_larp_exe: &Path, _game_exe: &Path, _mb: u32) -> anyhow::Result<()> {
    bail!("The NVIDIA driver profile fix is available on Windows only.");
}

#[cfg(windows)]
#[repr(C)]
struct ShellExecuteInfoW {
    cb_size: u32,
    f_mask: u32,
    hwnd: *mut std::ffi::c_void,
    verb: *const u16,
    file: *const u16,
    parameters: *const u16,
    directory: *const u16,
    show: i32,
    h_inst_app: *mut std::ffi::c_void,
    id_list: *mut std::ffi::c_void,
    class: *const u16,
    hkey_class: *mut std::ffi::c_void,
    hot_key: u32,
    icon_or_monitor: *mut std::ffi::c_void,
    process: *mut std::ffi::c_void,
}

#[cfg(windows)]
#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteExW(info: *mut ShellExecuteInfoW) -> i32;
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn WaitForSingleObject(handle: *mut std::ffi::c_void, milliseconds: u32) -> u32;
    fn GetExitCodeProcess(handle: *mut std::ffi::c_void, exit_code: *mut u32) -> i32;
    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
}
fn send(sender: &Sender<UiEvent>, event: UiEvent) {
    let _ = sender.send(event);
}
