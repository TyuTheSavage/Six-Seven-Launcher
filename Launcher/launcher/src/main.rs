#![windows_subsystem = "windows"]
#![allow(non_snake_case)]

use std::ffi::{c_void, OsStr};
use std::fs::{self, File};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicIsize, Ordering};

const WM_CREATE: u32 = 1;
const WM_DESTROY: u32 = 2;
const WM_COMMAND: u32 = 0x0111;
const WM_SETFONT: u32 = 0x0030;
const ES_AUTOHSCROLL: u32 = 0x0080;
const WS_CHILD: u32 = 0x40000000;
const WS_VISIBLE: u32 = 0x10000000;
const WS_TABSTOP: u32 = 0x00010000;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
const OFN_NOCHANGEDIR: u32 = 0x00000008;
const OFN_PATHMUSTEXIST: u32 = 0x00000800;
const OFN_FILEMUSTEXIST: u32 = 0x00001000;
const MB_OK: u32 = 0;
const MB_ICONERROR: u32 = 0x10;
const CREATE_NO_WINDOW: u32 = 0x08000000;
const SW_SHOW: i32 = 5;
const ID_EXE: usize = 1001;
const ID_DLSS: usize = 1002;
const ID_FSR: usize = 1003;
const ID_BROWSE_EXE: usize = 1004;
const ID_BROWSE_DLSS: usize = 1005;
const ID_BROWSE_FSR: usize = 1006;
const ID_LAUNCH: usize = 1007;

static MAIN: AtomicIsize = AtomicIsize::new(0);
static EXE_EDIT: AtomicIsize = AtomicIsize::new(0);
static DLSS_EDIT: AtomicIsize = AtomicIsize::new(0);
static FSR_EDIT: AtomicIsize = AtomicIsize::new(0);
static STATUS: AtomicIsize = AtomicIsize::new(0);
static INSTANCE: AtomicIsize = AtomicIsize::new(0);

#[repr(C)] struct Point { x: i32, y: i32 }
#[repr(C)] struct Msg { hwnd: Hwnd, message: u32, wParam: usize, lParam: isize, time: u32, pt: Point, lPrivate: u32 }
#[repr(C)] struct WndClassW {
    style: u32, lpfnWndProc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
    cbClsExtra: i32, cbWndExtra: i32, hInstance: Handle, hIcon: Handle, hCursor: Handle,
    hbrBackground: Handle, lpszMenuName: *const u16, lpszClassName: *const u16,
}
#[repr(C)] struct OpenFileNameW {
    lStructSize: u32, hwndOwner: Hwnd, hInstance: Handle, lpstrFilter: *const u16,
    lpstrCustomFilter: *mut u16, nMaxCustFilter: u32, nFilterIndex: u32, lpstrFile: *mut u16,
    nMaxFile: u32, lpstrFileTitle: *mut u16, nMaxFileTitle: u32, lpstrInitialDir: *const u16,
    lpstrTitle: *const u16, Flags: u32, nFileOffset: u16, nFileExtension: u16,
    lpstrDefExt: *const u16, lCustData: isize, lpfnHook: *mut c_void, lpTemplateName: *const u16,
    pvReserved: *mut c_void, dwReserved: u32, FlagsEx: u32,
}
type Handle = *mut c_void;
type Hwnd = Handle;

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32,
        x: i32, y: i32, width: i32, height: i32, parent: Hwnd, menu: Handle, instance: Handle, param: *mut c_void) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize;
    fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn SendMessageW(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize;
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max: i32) -> i32;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, title: *const u16, flags: u32) -> i32;
    fn GetSysColorBrush(index: i32) -> Handle;
    fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    fn LoadIconW(instance: Handle, name: *const u16) -> Handle;
    fn PostQuitMessage(exit_code: i32);
}
#[link(name = "kernel32")] unsafe extern "system" { fn GetModuleHandleW(name: *const u16) -> Handle; }
#[link(name = "gdi32")] unsafe extern "system" { fn GetStockObject(index: i32) -> Handle; }
#[link(name = "comdlg32")] unsafe extern "system" { fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> i32; }

fn wide(s: &str) -> Vec<u16> { OsStr::new(s).encode_wide().chain(Some(0)).collect() }
fn hwnd(slot: &AtomicIsize) -> Hwnd { slot.load(Ordering::Relaxed) as Hwnd }
fn set_text(target: Hwnd, text: &str) { unsafe { SetWindowTextW(target, wide(text).as_ptr()); } }
fn read_text(target: Hwnd) -> String {
    let mut buf = vec![0u16; 32768];
    let n = unsafe { GetWindowTextW(target, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize]).trim().to_owned()
}
fn create(parent: Hwnd, class: &str, title: &str, style: u32, x: i32, y: i32, w: i32, h: i32, id: usize) -> Hwnd {
    let c = wide(class); let t = wide(title);
    let control = unsafe { CreateWindowExW(0, c.as_ptr(), t.as_ptr(), WS_CHILD | WS_VISIBLE | style,
        x, y, w, h, parent, id as Handle, INSTANCE.load(Ordering::Relaxed) as Handle, std::ptr::null_mut()) };
    if !control.is_null() { unsafe { SendMessageW(control, WM_SETFONT, GetStockObject(17) as usize, 1); } }
    control
}
fn show_error(message: &str) { unsafe { MessageBoxW(hwnd(&MAIN), wide(message).as_ptr(), wide("VIctory Launcher").as_ptr(), MB_OK | MB_ICONERROR); } }
fn app_root() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .ok_or_else(|| "Windows did not provide LOCALAPPDATA or APPDATA.".to_owned())?;
    Ok(base.join("VIctory"))
}
fn preferences_path() -> Result<PathBuf, String> { Ok(app_root()?.join("launcher-settings.txt")) }
fn load_preferences() -> [String; 3] {
    let mut values: [String; 3] = std::array::from_fn(|_| String::new());
    if let Ok(path) = preferences_path() {
        if let Ok(text) = fs::read_to_string(path) {
            let lines: Vec<&str> = text.lines().collect();
            values[0] = lines.first().copied().unwrap_or_default().to_owned();
            // Read settings saved by the earlier combined launcher too.
            if lines.len() >= 8 {
                if lines.get(5).is_some_and(|value| *value == "nvidia") {
                    values[1] = lines.get(1).copied().unwrap_or_default().to_owned();
                    values[2] = lines.get(7).copied().unwrap_or_default().to_owned();
                } else {
                    values[2] = lines.get(1).copied().unwrap_or_default().to_owned();
                }
            } else {
                values[1] = lines.get(1).copied().unwrap_or_default().to_owned();
                values[2] = lines.get(2).copied().unwrap_or_default().to_owned();
            }
        }
    }
    values
}
fn save_preferences(exe: &str, dlss: &str, fsr: &str) -> Result<(), String> {
    let path = preferences_path()?;
    fs::create_dir_all(path.parent().ok_or("Cannot find settings folder.")?).map_err(|e| e.to_string())?;
    fs::write(path, format!("{exe}\n{dlss}\n{fsr}\n")).map_err(|e| e.to_string())
}
fn toml_quote(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() { match ch { '\\' => out.push_str("\\\\"), '"' => out.push_str("\\\""), '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"), c if c.is_control() => out.push(' '), c => out.push(c) } }
    out.push('"'); out
}

const EMBEDDED_RUNTIME: &[u8] = include_bytes!(env!("VICTORY_EMBEDDED_NVIDIA_RUNTIME"));
const EMBEDDED_PLAY: &[u8] = include_bytes!(env!("VICTORY_EMBEDDED_NVIDIA_PLAY"));
fn fnv64(bytes: &[u8]) -> u64 { let mut hash = 0xcbf29ce484222325u64; for byte in bytes { hash ^= u64::from(*byte); hash = hash.wrapping_mul(0x100000001b3); } hash }
fn stage_bundle() -> Result<(PathBuf, PathBuf), String> {
    let root = app_root()?;
    let id = fnv64(EMBEDDED_RUNTIME) ^ fnv64(EMBEDDED_PLAY).rotate_left(23);
    let bundle = root.join(format!("bundle-nvidia-{id:016x}"));
    let scripts = bundle.join("scripts");
    let runtime = bundle.join("target").join("release");
    fs::create_dir_all(&scripts).map_err(|e| format!("Cannot create {}: {e}", scripts.display()))?;
    fs::create_dir_all(&runtime).map_err(|e| format!("Cannot create {}: {e}", runtime.display()))?;
    let binary = runtime.join("victory.exe");
    let script = scripts.join("play-foxhound.ps1");
    if !binary.is_file() { fs::write(&binary, EMBEDDED_RUNTIME).map_err(|e| format!("Cannot extract embedded runtime: {e}"))?; }
    if !script.is_file() { fs::write(&script, EMBEDDED_PLAY).map_err(|e| format!("Cannot extract embedded play script: {e}"))?; }
    Ok((bundle, script))
}
fn write_config(bundle: &Path, exe: &Path) -> Result<PathBuf, String> {
    let root = app_root()?;
    let exe_dir = exe.parent().ok_or("The selected executable has no parent folder.")?;
    let cache = root.join("cache-nvidia");
    let data = root.join("data");
    fs::create_dir_all(&root).map_err(|e| format!("Cannot create {}: {e}", root.display()))?;
    let text = format!("# Created by VIctory Launcher.\n\n[paths]\ngame_dir = {}\ncache_dir = {}\ndata_dir = {}\n",
        toml_quote(&exe_dir.to_string_lossy()), toml_quote(&cache.to_string_lossy()), toml_quote(&data.to_string_lossy()));
    let config = bundle.join("victory.toml");
    fs::write(&config, text).map_err(|e| format!("Cannot write {}: {e}", config.display()))?;
    Ok(config)
}
fn launch() -> Result<String, String> {
    let exe = PathBuf::from(read_text(hwnd(&EXE_EDIT)));
    if !exe.is_file() || !exe.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")) { return Err("Choose an existing game .exe file.".into()); }
    let dlss_text = read_text(hwnd(&DLSS_EDIT));
    let fsr_text = read_text(hwnd(&FSR_EDIT));
    let dlss_dir = if dlss_text.is_empty() { None } else { Some(PathBuf::from(&dlss_text)) };
    let fsr_dir = if fsr_text.is_empty() { None } else { Some(PathBuf::from(&fsr_text)) };
    if let Some(dir) = dlss_dir.as_deref() {
        if !dir.join("sl.interposer.dll").is_file() { return Err("The DLSS folder must contain NVIDIA's sl.interposer.dll (usually Streamline\\bin\\x64).".into()); }
    }
    if let Some(dir) = fsr_dir.as_deref() {
        if !dir.is_dir() { return Err("Choose an existing AMD FidelityFX DLL folder.".into()); }
        let required = ["amd_fidelityfx_loader_dx12.dll", "amd_fidelityfx_upscaler_dx12.dll", "amd_fidelityfx_framegeneration_dx12.dll"];
        let missing: Vec<&str> = required.iter().copied().filter(|name| !dir.join(name).is_file()).collect();
        if !missing.is_empty() { return Err(format!("The FSR folder is missing required SDK files: {}", missing.join(", "))); }
    }
    let (bundle, script) = stage_bundle()?;
    let config = write_config(&bundle, &exe)?;
    save_preferences(&exe.to_string_lossy(), dlss_text.trim(), fsr_text.trim())?;
    let root = app_root()?;
    let log_path = root.join("launcher-nvidia.log");
    let log = File::create(&log_path).map_err(|e| format!("Cannot write launch log: {e}"))?;
    let stderr = log.try_clone().map_err(|e| e.to_string())?;
    let mut command = Command::new("powershell.exe");
    command.arg("-NoLogo").arg("-NoProfile").arg("-NonInteractive").arg("-WindowStyle").arg("Hidden")
        .arg("-ExecutionPolicy").arg("Bypass").arg("-File").arg(&script).arg("-Exe").arg(&exe)
        .arg("-Build").arg("release").arg("-Dlss").arg("quality").arg("-FgType").arg("auto")
        .current_dir(&bundle).stdout(Stdio::from(log)).stderr(Stdio::from(stderr)).creation_flags(CREATE_NO_WINDOW);
    for (key, _) in std::env::vars_os() { if key.to_string_lossy().starts_with("VICTORY_") { command.env_remove(key); } }
    command.env("VICTORY_CONFIG", &config);
    if let Some(dir) = dlss_dir { command.env("VICTORY_STREAMLINE_DIR", dir); }
    if let Some(dir) = fsr_dir { command.env("VICTORY_FIDELITYFX_DIR", dir); }
    command.spawn().map_err(|e| format!("Could not start embedded VIctory runtime: {e}"))?;
    Ok(format!("Game started. Graphics settings stay in the in-game F1 menu.\nLog: {}", log_path.display()))
}

fn pick_file(owner: Hwnd, title: &str, filter: &str) -> Option<String> {
    let mut file = vec![0u16; 32768]; let filter = wide(filter); let title = wide(title);
    let mut ofn = OpenFileNameW { lStructSize: std::mem::size_of::<OpenFileNameW>() as u32, hwndOwner: owner,
        hInstance: std::ptr::null_mut(), lpstrFilter: filter.as_ptr(), lpstrCustomFilter: std::ptr::null_mut(), nMaxCustFilter: 0,
        nFilterIndex: 1, lpstrFile: file.as_mut_ptr(), nMaxFile: file.len() as u32, lpstrFileTitle: std::ptr::null_mut(), nMaxFileTitle: 0,
        lpstrInitialDir: std::ptr::null(), lpstrTitle: title.as_ptr(), Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        nFileOffset: 0, nFileExtension: 0, lpstrDefExt: std::ptr::null(), lCustData: 0, lpfnHook: std::ptr::null_mut(),
        lpTemplateName: std::ptr::null(), pvReserved: std::ptr::null_mut(), dwReserved: 0, FlagsEx: 0 };
    if unsafe { GetOpenFileNameW(&mut ofn) } != 0 { let n = file.iter().position(|c| *c == 0).unwrap_or(file.len()); Some(String::from_utf16_lossy(&file[..n])) } else { None }
}
unsafe extern "system" fn window_proc(window: Hwnd, message: u32, wp: usize, _lp: isize) -> isize {
    match message {
        WM_CREATE => {
            MAIN.store(window as isize, Ordering::Relaxed);
            create(window, "STATIC", "VICTORY", WS_VISIBLE, 30, 22, 650, 38, 0);
            create(window, "STATIC", "Set your game and graphics library folders", WS_VISIBLE, 32, 58, 650, 24, 0);
            create(window, "STATIC", "Game executable", WS_VISIBLE, 32, 112, 650, 20, 0);
            let exe = create(window, "EDIT", "", WS_TABSTOP | ES_AUTOHSCROLL, 32, 137, 560, 30, ID_EXE); EXE_EDIT.store(exe as isize, Ordering::Relaxed);
            create(window, "BUTTON", "Browse", WS_TABSTOP, 606, 137, 104, 30, ID_BROWSE_EXE);
            create(window, "STATIC", "NVIDIA DLSS files folder  ·  Streamline bin\\x64", WS_VISIBLE, 32, 196, 650, 20, 0);
            let dlss = create(window, "EDIT", "", WS_TABSTOP | ES_AUTOHSCROLL, 32, 221, 560, 30, ID_DLSS); DLSS_EDIT.store(dlss as isize, Ordering::Relaxed);
            create(window, "BUTTON", "Browse", WS_TABSTOP, 606, 221, 104, 30, ID_BROWSE_DLSS);
            create(window, "STATIC", "AMD FidelityFX files folder  ·  FSR 4 and FSR 3 frame generation", WS_VISIBLE, 32, 280, 650, 20, 0);
            let fsr = create(window, "EDIT", "", WS_TABSTOP | ES_AUTOHSCROLL, 32, 305, 560, 30, ID_FSR); FSR_EDIT.store(fsr as isize, Ordering::Relaxed);
            create(window, "BUTTON", "Browse", WS_TABSTOP, 606, 305, 104, 30, ID_BROWSE_FSR);
            create(window, "STATIC", "Leave an SDK folder empty if you do not use it. Graphics options are managed in the F1 menu.", WS_VISIBLE, 32, 365, 680, 42, 0);
            let launch = create(window, "BUTTON", "Save paths and launch", WS_TABSTOP, 32, 423, 220, 42, ID_LAUNCH);
            let status = create(window, "STATIC", "", WS_VISIBLE, 275, 421, 440, 46, 0); STATUS.store(status as isize, Ordering::Relaxed);
            create(window, "STATIC", "Copyright © 2026 TyuTheSavage", WS_VISIBLE, 32, 486, 680, 22, 0);
            let values = load_preferences();
            if !values[0].is_empty() { set_text(exe, &values[0]); }
            if !values[1].is_empty() { set_text(dlss, &values[1]); }
            if !values[2].is_empty() { set_text(fsr, &values[2]); }
            unsafe { SendMessageW(launch, WM_SETFONT, GetStockObject(17) as usize, 1); }
            0
        }
        WM_COMMAND => {
            match wp & 0xffff {
                ID_BROWSE_EXE => if let Some(path) = pick_file(window, "Select the game executable", "Executable files\0*.exe\0All files\0*.*\0") { set_text(hwnd(&EXE_EDIT), &path); },
                ID_BROWSE_DLSS => if let Some(path) = pick_file(window, "Select NVIDIA sl.interposer.dll", "Streamline interposer\0sl.interposer.dll\0DLL files\0*.dll\0All files\0*.*\0") { if let Some(parent) = Path::new(&path).parent() { set_text(hwnd(&DLSS_EDIT), &parent.to_string_lossy()); } },
                ID_BROWSE_FSR => if let Some(path) = pick_file(window, "Select AMD FidelityFX upscaler DLL", "FidelityFX upscaler\0amd_fidelityfx_upscaler_dx12.dll\0DLL files\0*.dll\0All files\0*.*\0") { if let Some(parent) = Path::new(&path).parent() { set_text(hwnd(&FSR_EDIT), &parent.to_string_lossy()); } },
                ID_LAUNCH => match launch() { Ok(msg) => set_text(hwnd(&STATUS), &msg), Err(msg) => show_error(&msg) },
                _ => {}
            }
            0
        }
        WM_DESTROY => { unsafe { PostQuitMessage(0); } 0 }
        _ => unsafe { DefWindowProcW(window, message, wp, _lp) },
    }
}

fn main() {
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null()); INSTANCE.store(instance as isize, Ordering::Relaxed);
        let class_name = wide("VIctoryLauncherWindow"); let title = wide("VIctory Launcher");
        let class = WndClassW { style: 0x0001 | 0x0002, lpfnWndProc: Some(window_proc), cbClsExtra: 0, cbWndExtra: 0,
            hInstance: instance, hIcon: LoadIconW(instance, 1usize as *const u16), hCursor: LoadCursorW(std::ptr::null_mut(), 32512usize as *const u16),
            hbrBackground: GetSysColorBrush(5), lpszMenuName: std::ptr::null(), lpszClassName: class_name.as_ptr() };
        if RegisterClassW(&class) == 0 { return; }
        let window = CreateWindowExW(0, class_name.as_ptr(), title.as_ptr(), WS_OVERLAPPEDWINDOW, 120, 120, 760, 570,
            std::ptr::null_mut(), std::ptr::null_mut(), instance, std::ptr::null_mut());
        if window.is_null() { return; }
        ShowWindow(window, SW_SHOW); UpdateWindow(window);
        let mut msg = Msg { hwnd: std::ptr::null_mut(), message: 0, wParam: 0, lParam: 0, time: 0, pt: Point { x: 0, y: 0 }, lPrivate: 0 };
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
    }
}
