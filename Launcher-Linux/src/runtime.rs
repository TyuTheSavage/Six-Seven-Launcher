use std::{
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, mpsc::Sender},
    thread,
};

use anyhow::{Context, anyhow, bail};
use chrono::Local;
use serde::{Deserialize, Serialize};
use tracing::info;

pub const NVIDIA_TAG: &str = concat!(
    "LarpCity ",
    env!("LARP_RELEASE_TAG"),
    " (",
    env!("LARP_SOURCE_COMMIT_SHORT"),
    ")"
);
pub const AMD_TAG: &str = NVIDIA_TAG;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gpu { Nvidia, Amd }
impl Gpu {
    pub fn label(self) -> &'static str { match self { Self::Nvidia => "NVIDIA · LARP", Self::Amd => "AMD · LARP" } }
    pub fn tag(self) -> &'static str { match self { Self::Nvidia => NVIDIA_TAG, Self::Amd => AMD_TAG } }
    fn as_arg(self) -> &'static str { match self { Self::Nvidia => "nvidia", Self::Amd => "amd" } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsoleProfile { SeriesS, #[default] SeriesX }
impl ConsoleProfile { pub fn as_arg(self) -> &'static str { match self { Self::SeriesS => "series-s", Self::SeriesX => "series-x" } } }

const AMD_DEFAULT_OPTIONS: &str = "frame_rate = default\nstream_budget = default\nwave_lanes = default\ndarner_mouse = default\nfsr_fg_version = default\ngpu_debug = on\nheap_first_lane = default\npipeline_wait = full\ncpu_cores = fast\ncompile_threads = default\nleave_out = none\nfg_hudless = off\nheap_nonuniform = default\nno_live_quads = default\namd_leave_out = default\ndefer_discards = off\npipeline_hold = all\nfg_proxy = off\nantilag2 = menu\nxess_fg = 2\ngame_taa = auto\n";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub game_exe: Option<PathBuf>, pub console: ConsoleProfile, pub last_gpu: Option<Gpu>, pub storage_dir: Option<PathBuf>,
    pub amd_rx6000_fix: bool, pub nvidia_heap_fix: bool, pub nvidia_heap_mb: u32,
    pub vi_radio_enabled: bool,
    pub nvidia_frame_rate: String, pub nvidia_stream_budget: String,
    pub amd_options_ini: String,
}
impl Default for Settings {
    fn default() -> Self { Self { game_exe: None, console: ConsoleProfile::default(), last_gpu: None, storage_dir: None,
        amd_rx6000_fix: true, nvidia_heap_fix: false, nvidia_heap_mb: 2048, vi_radio_enabled: false,
        nvidia_frame_rate: "60".into(), nvidia_stream_budget: "default".into(),
        amd_options_ini: AMD_DEFAULT_OPTIONS.to_owned() } }
}

#[derive(Clone, Debug)]
pub struct AppPaths { pub root: PathBuf, pub config: PathBuf, pub larp_data: PathBuf, pub logs: PathBuf, location_file: PathBuf }
impl AppPaths {
    pub fn discover() -> anyhow::Result<Self> {
        let home = std::env::var_os("HOME").map(PathBuf::from).ok_or_else(|| anyhow!("HOME is not set"))?;
        let data_home = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".local/share"));
        let config_home = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".config"));
        let default_root = data_home.join("Six-Seven Launcher Linux");
        let location_file = config_home.join("six-seven-launcher-linux").join("storage-location.json");
        let selected_root = fs::read(&location_file).ok().and_then(|bytes| serde_json::from_slice::<Option<PathBuf>>(&bytes).ok()).flatten();
        let root = selected_root.clone().unwrap_or(default_root);
        let config = root.join("config");
        let larp_data = root.join("Larp");
        let logs = root.join("logs");
        for path in [&root, &config, &larp_data, &logs] { fs::create_dir_all(path).with_context(|| format!("create {}", path.display()))?; }
        let user_env = config.join("linux.env");
        if !user_env.exists() {
            let template = runtime_root().join("linux/config.example.env");
            if template.is_file() { fs::copy(template, &user_env).context("install initial Linux runtime configuration")?; }
            else { fs::write(&user_env, "# Linux/Proton options for Six-Seven Launcher\n")?; }
        }
        Ok(Self { root, config, larp_data, logs, location_file })
    }
    pub fn settings_file(&self) -> PathBuf { self.root.join("settings.json") }
}

fn runtime_root() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() { let adjacent = parent.join("runtime/larp"); if adjacent.join("linux/run.sh").is_file() { return adjacent; } }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime/larp")
}

pub fn set_storage_root(paths: &AppPaths, root: PathBuf) -> anyhow::Result<AppPaths> {
    fs::create_dir_all(&root).with_context(|| format!("create {}", root.display()))?;
    if paths.root != root {
        copy_missing(&paths.root, &root)?;
    }
    let larp_data = root.join("Larp");
    let logs = root.join("logs");
    fs::create_dir_all(&larp_data)?;
    fs::create_dir_all(&logs)?;
    let config = root.join("config");
    fs::create_dir_all(&config)?;
    let template = runtime_root().join("linux/config.example.env");
    let user_env = config.join("linux.env");
    if !user_env.exists() && template.is_file() { fs::copy(template, user_env)?; }
    Ok(AppPaths { root, config, larp_data, logs, location_file: paths.location_file.clone() })
}

fn copy_missing(source: &Path, destination: &Path) -> anyhow::Result<()> {
    let source = fs::canonicalize(source).unwrap_or_else(|_| source.to_path_buf());
    let destination = fs::canonicalize(destination).unwrap_or_else(|_| destination.to_path_buf());
    if destination == source { return Ok(()); }
    if destination.starts_with(&source) || source.starts_with(&destination) {
        bail!("Choose a data folder outside the current launcher data folder.");
    }
    copy_tree(&source, &destination)
}

fn copy_tree(source: &Path, destination: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source).with_context(|| format!("read {}", source.display()))? {
        let entry = entry?;
        let from = entry.path();
        let to = destination.join(entry.file_name());
        if from.is_dir() { copy_tree(&from, &to)?; }
        else if !to.exists() { fs::copy(&from, &to).with_context(|| format!("copy {} to {}", from.display(), to.display()))?; }
    }
    Ok(())
}

pub fn load_settings(paths: &AppPaths) -> Settings {
    fs::read(paths.settings_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
pub fn save_settings(paths: &AppPaths, settings: &Settings) -> anyhow::Result<()> {
    let file = paths.settings_file();
    fs::write(&file, serde_json::to_vec_pretty(settings)?).with_context(|| format!("write {}", file.display()))?;
    if let Some(parent) = paths.location_file.parent() { fs::create_dir_all(parent)?; }
    fs::write(&paths.location_file, serde_json::to_vec(&settings.storage_dir)?)?;
    Ok(())
}
pub fn hydrate_profile_configs(paths: &AppPaths, settings: &mut Settings) {
    if let Ok(text) = fs::read_to_string(paths.larp_data.join("options.ini")) {
        settings.amd_options_ini = text;
    }
}
pub fn save_profile_configs(paths: &AppPaths, settings: &Settings) -> anyhow::Result<()> {
    fs::write(paths.larp_data.join("options.ini"), &settings.amd_options_ini)?;
    Ok(())
}

#[derive(Debug)]
pub enum UiEvent { Status(String), Log(String), Started { gpu: Gpu, console: ConsoleProfile }, Finished { gpu: Gpu, result: Result<(), String> } }

pub fn launch(paths: AppPaths, game_exe: PathBuf, gpu: Gpu, console: ConsoleProfile, settings: Settings, events: Sender<UiEvent>) -> anyhow::Result<()> {
    if !game_exe.is_file() { bail!("The saved game executable is missing: {}", game_exe.display()); }
    if !game_exe.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")) { bail!("Choose the game's Windows .exe file."); }
    let root = runtime_root();
    let run_script = root.join("linux/run.sh");
    if !run_script.is_file() { bail!("Linux Larp runtime is missing at {}. Run build.sh in Launcher-Linux.", root.display()); }
    let larp_exe = root.join("bin/larp.exe");
    if !larp_exe.is_file() { bail!("Compiled Larp executable is missing at {}. Run build.sh in Launcher-Linux.", larp_exe.display()); }
    if !root.join("bin/shader-replace").is_dir() { bail!("Compiled shader replacement files are missing from {}.", root.display()); }
    let mods_dir = root.join("mods");
    fs::create_dir_all(&mods_dir)?;
    let _radio_asi = prepare_vi_radio_asi(&mods_dir, settings.vi_radio_enabled)?;
    let mut radio_backend = None;
    if settings.vi_radio_enabled {
        let asi = mods_dir.join("vi_radio.asi");
        if !asi.is_file() { bail!("VI Radio is enabled, but {} is missing. Put vi_radio.asi in the runtime mods folder beside bin.", asi.display()); }
        let backend = mods_dir.join("vi_radio_linux.py");
        if !backend.is_file() { bail!("VI Radio is enabled on Linux, but {} is missing.", backend.display()); }
        let child = Command::new("python3")
            .arg(&backend)
            .current_dir(&mods_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| {
                format!(
                    "start VI Radio Linux backend with python3: {}",
                    backend.display()
                )
            })?;
        radio_backend = Some(BackendGuard(child));
    }
    if gpu == Gpu::Amd { save_profile_configs(&paths, &settings)?; }
    let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let run_log = paths.logs.join(format!("run-{stamp}.log"));
    let mut command = Command::new("bash");
    let configured_rate = if gpu == Gpu::Nvidia { settings.nvidia_frame_rate.clone() } else { ini_value(&settings.amd_options_ini, "frame_rate").unwrap_or_else(|| "60".into()) };
    let frame_rate = if configured_rate == "default" { "60".to_owned() } else { configured_rate };
    command.arg(run_script).arg("--setup").arg("--gpu").arg(gpu.as_arg()).arg(&game_exe).arg("--").arg("--console").arg(console.as_arg())
        .current_dir(&root).env("LARP_HOME", &paths.larp_data).env("LARP_LINUX_CONFIG", paths.config.join("linux.env"))
        .env("LARP_FRAME_RATE", frame_rate)
        .env("LARP_LOG", "info").stdout(Stdio::piped()).stderr(Stdio::piped());
    if settings.vi_radio_enabled { command.env("VI_RADIO_LINUX_BRIDGE", "1"); }
    else { command.env_remove("VI_RADIO_LINUX_BRIDGE"); }
    let stream_budget = if gpu == Gpu::Nvidia { settings.nvidia_stream_budget.trim().to_owned() } else { ini_value(&settings.amd_options_ini, "stream_budget").unwrap_or_default() };
    if !stream_budget.is_empty() && stream_budget != "default" { command.arg("--stream-budget").arg(stream_budget); }
    if gpu == Gpu::Amd && !settings.amd_rx6000_fix { command.env("LARP_HEAP_FIRST_LANE", "0"); }
    info!(gpu = gpu.label(), source = NVIDIA_TAG, game = %game_exe.display(), runtime = %root.display(), data = %paths.larp_data.display(), "launching Larp through Linux Proton runtime");
    let mut child = command.spawn().context("start Linux Larp setup and runtime")?;
    let _ = events.send(UiEvent::Started { gpu, console });
    let log_file = Arc::new(Mutex::new(OpenOptions::new().create(true).append(true).open(&run_log)?));
    let mut readers = Vec::new();
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    readers.push(stream_output(stdout, "out", events.clone(), log_file.clone()));
    readers.push(stream_output(stderr, "err", events.clone(), log_file.clone()));
    let _ = events.send(UiEvent::Status(format!("{} · Preparing Proton and starting Larp", gpu.label())));
    let status = child.wait().context("wait for Larp process")?;
    drop(radio_backend.take());
    for reader in readers { let _ = reader.join(); }
    if status.success() { Ok(()) } else { bail!("Linux runtime exited with {status}. Review {}", run_log.display()); }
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

struct BackendGuard(Child);
impl Drop for BackendGuard {
    fn drop(&mut self) {
        // SIGINT is the process-level equivalent of Ctrl+C. The Python helper
        // catches it as KeyboardInterrupt and runs its finally cleanup to
        // restore Spotify routing and unload its virtual sink.
        let pid = self.0.id().to_string();
        let _ = Command::new("kill").arg("-INT").arg(pid).status();

        // Give the helper time to finish its cleanup. Keep a hard-stop fallback
        // in case it is stuck or has already stopped responding.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while std::time::Instant::now() < deadline {
            match self.0.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) => thread::sleep(std::time::Duration::from_millis(50)),
                Err(_) => break,
            }
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn ini_value(text: &str, key: &str) -> Option<String> { text.lines().find_map(|line| { let (k,v)=line.split_once('=')?; if k.trim().eq_ignore_ascii_case(key) { Some(v.trim().to_owned()) } else { None } }) }

fn stream_output<R: Read + Send + 'static>(stream: R, name: &'static str, events: Sender<UiEvent>, log_file: Arc<Mutex<std::fs::File>>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        for line in BufReader::new(stream).lines().map_while(Result::ok) {
            let _ = events.send(UiEvent::Log(line.clone()));
            if let Ok(mut file) = log_file.lock() { let _ = writeln!(file, "[{name}] {line}"); }
        }
    })
}
