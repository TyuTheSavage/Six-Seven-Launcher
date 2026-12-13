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
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tracing::{debug, info, warn};

pub const NVIDIA_TAG: &str = env!("SIXSEVEN_NVIDIA_TAG");
pub const AMD_TAG: &str = env!("SIXSEVEN_AMD_TAG");
pub const INTEL_TAG: &str = env!("SIXSEVEN_INTEL_TAG");
pub const MINIXS_TAG: &str = env!("SIXSEVEN_MINIXS_TAG");
const NVIDIA_EXE: &[u8] = include_bytes!(env!("SIXSEVEN_NVIDIA_BIN"));
const AMD_EXE: &[u8] = include_bytes!(env!("SIXSEVEN_AMD_BIN"));
const INTEL_EXE: &[u8] = include_bytes!(env!("SIXSEVEN_INTEL_BIN"));
const MINIXS_EXE: &[u8] = include_bytes!(env!("SIXSEVEN_MINIXS_BIN"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gpu {
    Nvidia,
    Amd,
    Intel,
    MiniXS,
}

impl Gpu {
    pub fn label(self) -> &'static str {
        match self {
            Self::Nvidia => "NVIDIA · LARP",
            Self::Amd => "AMD · LARP-AMD",
            Self::Intel => "Intel · LARP-Intel",
            Self::MiniXS => "MiniXS",
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::Nvidia => NVIDIA_TAG,
            Self::Amd => AMD_TAG,
            Self::Intel => INTEL_TAG,
            Self::MiniXS => MINIXS_TAG,
        }
    }

    fn embedded_exe(self) -> &'static [u8] {
        match self {
            Self::Nvidia => NVIDIA_EXE,
            Self::Amd => AMD_EXE,
            Self::Intel => INTEL_EXE,
            Self::MiniXS => MINIXS_EXE,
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
    pub minixs_nvidia_heap_fix: bool,
    pub minixs_mfg_unlocker: bool,
    pub vi_radio_enabled: bool,
    pub nvidia_frame_rate: String,
    pub nvidia_stream_budget: String,
    pub amd_options_ini: String,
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
            minixs_nvidia_heap_fix: false,
            minixs_mfg_unlocker: false,
            vi_radio_enabled: false,
            nvidia_frame_rate: "60".into(),
            nvidia_stream_budget: "default".into(),
            amd_options_ini: AMD_DEFAULT_OPTIONS.to_owned(),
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
        for gpu in [Gpu::Nvidia, Gpu::Amd, Gpu::Intel, Gpu::MiniXS] {
            let profile = root.join(gpu_folder(gpu));
            fs::create_dir_all(&profile)?;
            if let Some(legacy_name) = legacy_gpu_folder(gpu) {
                let legacy = root.join(legacy_name);
                if legacy.is_dir() {
                    merge_directory(&legacy, &profile)?;
                }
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
        Gpu::Intel => "Larp-Intel",
        Gpu::MiniXS => "MiniXS",
    }
}

fn legacy_gpu_folder(gpu: Gpu) -> Option<&'static str> {
    match gpu {
        Gpu::Nvidia => Some("NVIDIA"),
        Gpu::Amd => Some("AMD"),
        Gpu::Intel => None,
        Gpu::MiniXS => None,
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
    for (name, value) in [("options.ini", &mut settings.amd_options_ini)] {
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
    Log(String),
    Started {
        gpu: Gpu,
        console: ConsoleProfile,
    },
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
    let data_dir = if gpu == Gpu::MiniXS {
        profile.clone()
    } else {
        let data = profile.join("data");
        fs::create_dir_all(&data)?;
        data
    };
    fs::create_dir_all(profile.join("logs"))?;

    if gpu == Gpu::Nvidia {
        write_nvidia_launch_options(&profile, &settings)?;
    }

    let engine_exe = bin.join(if gpu == Gpu::MiniXS {
        "MiniXS.exe"
    } else {
        "larp.exe"
    });
    install_compiled_engine(gpu, &engine_exe)?;
    install_runtime_package(&profile, gpu, &events)?;
    let mods_dir = profile.join("mods");
    fs::create_dir_all(&mods_dir)?;
    let _radio_asi = prepare_vi_radio_asi(&mods_dir, settings.vi_radio_enabled)?;
    if gpu == Gpu::Amd {
        write_profile_config(&profile.join("options.ini"), &settings.amd_options_ini)?;
    }

    if gpu == Gpu::Nvidia && settings.nvidia_heap_fix {
        ensure_nvidia_heap_fix(&profile, &engine_exe, &game_exe, settings.nvidia_heap_mb)?;
    } else if gpu == Gpu::MiniXS && settings.minixs_nvidia_heap_fix {
        ensure_nvidia_heap_fix(&profile, &engine_exe, &game_exe, 1024)?;
    }
    let mut command = Command::new(&engine_exe);
    if gpu == Gpu::MiniXS {
        command.arg("play").arg(&game_exe);
        if console == ConsoleProfile::SeriesS {
            command.arg("--series-s");
        }
    } else {
        command
            .arg("run")
            .arg(&game_exe)
            .arg("--execute")
            .arg("--console")
            .arg(console.as_arg());
    }
    command
        .current_dir(&profile)
        .env("LARP_GAME_DIR", game_exe.parent().unwrap_or(Path::new(".")))
        .env("LARP_CACHE_DIR", profile.join("cache"))
        .env("LARP_DATA_DIR", &data_dir)
        .env("LARP_DLSS_PATH", bin.join("dlss"))
        .env("LARP_STREAMLINE_DIR", bin.join("streamline"))
        .env("LARP_FSR_PATH", bin.join("fsr"))
        .env("LARP_SHADER_REPLACE", bin.join("shader-replace"))
        .env("LARP_SDL_PATH", &bin)
        .env("LARP_LOG", "info")
        .env("RUST_LOG", "info")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if gpu == Gpu::MiniXS && settings.minixs_mfg_unlocker {
        command.env("LARP_MFG_UNLOCKER", "1").env(
            "LARP_MFG_UNLOCKER_DLL",
            bin.join("mfg").join("MFGUnlocker.dll"),
        );
    } else if gpu == Gpu::MiniXS {
        command
            .env_remove("LARP_MFG_UNLOCKER")
            .env_remove("LARP_MFG_UNLOCKER_DLL");
    }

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
    let rendered_args = if gpu == Gpu::MiniXS {
        format!(
            "play \"{}\"{}",
            game_exe.display(),
            if console == ConsoleProfile::SeriesS {
                " --series-s"
            } else {
                ""
            }
        )
    } else {
        format!(
            "run \"{}\" --execute --console {}",
            game_exe.display(),
            console.as_arg()
        )
    };
    info!(
        gpu = gpu.label(),
        tag = gpu.tag(),
        exe = %engine_exe.display(),
        game = %game_exe.display(),
        profile = %profile.display(),
        args = %rendered_args,
        frame_rate = %frame_rate,
        stream_budget = %stream_budget,
        "starting selected runtime"
    );
    send(
        &events,
        UiEvent::Status(format!("Starting {}…", gpu.label())),
    );

    let mut child = command
        .spawn()
        .with_context(|| format!("start {}", engine_exe.display()))?;
    send(&events, UiEvent::Started { gpu, console });
    info!(
        pid = child.id(),
        runtime = gpu.label(),
        "runtime process started"
    );
    send(
        &events,
        UiEvent::Log(format!(
            "{} process started (PID {}).",
            gpu.label(),
            child.id()
        )),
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
        "runtime process exited"
    );
    if status.success() {
        send(
            &events,
            UiEvent::Status(format!("{} closed normally.", gpu.label())),
        );
        Ok(())
    } else {
        bail!(
            "{} exited with {}. See {}",
            gpu.label(),
            status,
            run_log.display()
        );
    }
}

fn prepare_vi_radio_asi(
    mods_dir: &Path,
    enabled: bool,
) -> anyhow::Result<Option<DisabledRadioAsi>> {
    let asi = mods_dir.join("vi_radio.asi");
    let parked = mods_dir.join("vi_radio.asi.launcher-disabled");
    if enabled {
        if !asi.exists() && parked.exists() {
            fs::rename(&parked, &asi)?;
        }
        if !asi.is_file() {
            bail!(
                "VI Radio is enabled, but {} is missing. Put vi_radio.asi in the runtime mods folder beside bin.",
                asi.display()
            );
        }
        Ok(None)
    } else if asi.exists() {
        if parked.exists() {
            bail!(
                "Cannot disable VI Radio because {} already exists; move that file out of the way first.",
                parked.display()
            );
        }
        fs::rename(&asi, &parked)
            .with_context(|| format!("temporarily disable {}", asi.display()))?;
        Ok(Some(DisabledRadioAsi { asi, parked }))
    } else {
        Ok(None)
    }
}

struct DisabledRadioAsi {
    asi: PathBuf,
    parked: PathBuf,
}
impl Drop for DisabledRadioAsi {
    fn drop(&mut self) {
        let _ = fs::rename(&self.parked, &self.asi);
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
    info!(runtime = gpu.label(), path = %destination.display(), bytes = bytes.len(), "installed source-built runtime executable");
    Ok(())
}

fn install_runtime_package(
    profile: &Path,
    gpu: Gpu,
    events: &Sender<UiEvent>,
) -> anyhow::Result<()> {
    let marker_path = profile.join("runtime-source.txt");
    let exe_dir = std::env::current_exe()?
        .parent()
        .context("launcher executable has no parent directory")?
        .to_path_buf();
    let bundle = exe_dir.join("offline-runtime").join(match gpu {
        Gpu::Nvidia => "nvidia",
        Gpu::Amd => "amd",
        Gpu::Intel => "intel",
        Gpu::MiniXS => "minixs",
    });
    let radio_asi_source = exe_dir.join("offline-runtime").join("vi_radio.asi");
    if !radio_asi_source.is_file() {
        bail!(
            "Bundled VI Radio ASI is missing: {}",
            radio_asi_source.display()
        );
    }
    let mods_dir = profile.join("mods");
    let radio_asi = mods_dir.join("vi_radio.asi");
    let parked_radio_asi = mods_dir.join("vi_radio.asi.launcher-disabled");
    let radio_toml_source = exe_dir.join("offline-runtime").join("vi_radio.toml");
    if radio_toml_source.is_file() {
        fs::create_dir_all(&mods_dir)?;
        let radio_toml = mods_dir.join("vi_radio.toml");
        fs::copy(&radio_toml_source, &radio_toml)
            .with_context(|| format!("install VI Radio settings at {}", radio_toml.display()))?;
        info!(runtime = gpu.label(), path = %radio_toml.display(), "installed bundled VI Radio settings");
    }
    if !radio_asi.exists() && !parked_radio_asi.exists() {
        fs::create_dir_all(&mods_dir)?;
        fs::copy(&radio_asi_source, &radio_asi)
            .with_context(|| format!("install bundled VI Radio ASI at {}", radio_asi.display()))?;
        info!(runtime = gpu.label(), path = %radio_asi.display(), "installed bundled VI Radio ASI");
    }
    let source_bin = bundle.join("bin");
    let manifest = fs::read_to_string(bundle.join("manifest.txt"))
        .context("offline runtime manifest is missing from the bundled runtime")?;
    let installed = fs::read_to_string(&marker_path).unwrap_or_default();
    let source_gaps = dependency_gaps(&bundle, gpu);
    if !source_gaps.is_empty() {
        bail!(
            "Offline runtime bundle is incomplete: {}",
            source_gaps.join(", ")
        );
    }
    if dependency_gaps(profile, gpu).is_empty() && installed.trim() == manifest.trim() {
        send(
            events,
            UiEvent::Status("Offline runtime files are ready.".to_owned()),
        );
        return Ok(());
    }

    send(
        events,
        UiEvent::Status("Installing local offline runtime files…".to_owned()),
    );
    let target_bin = profile.join("bin");
    fs::create_dir_all(&target_bin)?;
    for folder in [
        "dlss",
        "fsr",
        "shader-replace",
        "D3D12",
        "streamline",
        "mfg",
    ] {
        let source = source_bin.join(folder);
        if source.is_dir() {
            replace_directory(&source, &target_bin.join(folder))?;
            info!(gpu = gpu.label(), folder, "installed runtime directory");
        }
    }
    for file in ["SDL3.dll"] {
        let source = source_bin.join(file);
        if source.is_file() {
            fs::copy(&source, target_bin.join(file))?;
            info!(gpu = gpu.label(), file, "installed runtime file");
        }
    }

    let final_gaps = dependency_gaps(profile, gpu);
    if !final_gaps.is_empty() {
        bail!(
            "Runtime installation did not satisfy requirements: {}",
            final_gaps.join(", ")
        );
    }
    fs::write(&marker_path, manifest)?;
    info!(gpu = gpu.label(), "offline runtime installation complete");
    send(
        events,
        UiEvent::Log("Offline FSR, Agility and shader replacement files are ready.".to_owned()),
    );
    Ok(())
}

fn dependency_gaps(profile: &Path, gpu: Gpu) -> Vec<String> {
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
    if !bin.join("D3D12").join("D3D12Core.dll").is_file() {
        gaps.push("bin/D3D12/D3D12Core.dll".to_owned());
    }
    if !bin.join("D3D12").join("d3d12SDKLayers.dll").is_file() {
        gaps.push("bin/D3D12/d3d12SDKLayers.dll".to_owned());
    }
    if gpu == Gpu::MiniXS {
        if !bin.join("mfg").join("MFGUnlocker.dll").is_file() {
            gaps.push("bin/mfg/MFGUnlocker.dll".to_owned());
        }
    }
    if matches!(gpu, Gpu::Intel | Gpu::MiniXS) {
        for name in ["nvngx_dlss.dll", "nvngx_dlssg.dll"] {
            if !bin.join("dlss").join(name).is_file() {
                gaps.push(format!("bin/dlss/{name}"));
            }
        }
        for name in [
            "sl.interposer.dll",
            "sl.common.dll",
            "sl.dlss.dll",
            "sl.dlss_g.dll",
            "sl.reflex.dll",
            "sl.pcl.dll",
        ] {
            if !bin
                .join("streamline")
                .join("bin")
                .join("x64")
                .join(name)
                .is_file()
            {
                gaps.push(format!("bin/streamline/bin/x64/{name}"));
            }
        }
    }
    if gpu == Gpu::Intel && !folder_has_extension(&bin.join("shader-replace").join("intel"), "dxil")
    {
        gaps.push("bin/shader-replace/intel/*.dxil".to_owned());
    }
    if !folder_has_extension(&bin.join("shader-replace"), "dxil") {
        gaps.push("bin/shader-replace/*.dxil".to_owned());
    }
    gaps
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
