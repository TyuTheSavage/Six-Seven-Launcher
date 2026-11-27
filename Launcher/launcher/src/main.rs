#![windows_subsystem = "windows"]
#![allow(non_snake_case)]

use std::ffi::{c_void, OsStr};
use std::fs::{self, File};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicIsize, Ordering};

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_COMMAND: u32 = 0x0111;
const WM_SETFONT: u32 = 0x0030;
const CB_ADDSTRING: u32 = 0x0143;
const CB_SETCURSEL: u32 = 0x014E;
const CB_GETCURSEL: u32 = 0x0147;
const CBN_SELCHANGE: usize = 1;
const BM_GETCHECK: u32 = 0x00F0;
const BM_SETCHECK: u32 = 0x00F1;
const BST_CHECKED: usize = 1;
const BS_AUTOCHECKBOX: u32 = 0x00000003;
const CBS_DROPDOWNLIST: u32 = 0x0003;
const ES_AUTOHSCROLL: u32 = 0x0080;
const WS_CHILD: u32 = 0x40000000;
const WS_VISIBLE: u32 = 0x10000000;
const WS_TABSTOP: u32 = 0x00010000;
const WS_VSCROLL: u32 = 0x00200000;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
const OFN_NOCHANGEDIR: u32 = 0x00000008;
const OFN_PATHMUSTEXIST: u32 = 0x00000800;
const OFN_FILEMUSTEXIST: u32 = 0x00001000;
const MB_OK: u32 = 0x00000000;
const MB_ICONERROR: u32 = 0x00000010;
const CREATE_NO_WINDOW: u32 = 0x08000000;
const SW_SHOW: i32 = 5;
const ID_EXE: usize = 1001;
const ID_FX: usize = 1002;
const ID_BROWSE_EXE: usize = 1003;
const ID_BROWSE_FX: usize = 1004;
const ID_CONSOLE: usize = 1005;
const ID_FSR: usize = 1006;
const ID_RAY: usize = 1007;
const ID_LAUNCH: usize = 1008;

static MAIN: AtomicIsize = AtomicIsize::new(0);
static EXE_EDIT: AtomicIsize = AtomicIsize::new(0);
static FX_EDIT: AtomicIsize = AtomicIsize::new(0);
static CONSOLE_BOX: AtomicIsize = AtomicIsize::new(0);
static FSR_BOX: AtomicIsize = AtomicIsize::new(0);
static RAY_CHECK: AtomicIsize = AtomicIsize::new(0);
static STATUS: AtomicIsize = AtomicIsize::new(0);
static INSTANCE: AtomicIsize = AtomicIsize::new(0);

#[repr(C)]
struct Point { x: i32, y: i32 }
#[repr(C)]
struct Msg { hwnd: Hwnd, message: u32, wParam: usize, lParam: isize, time: u32, pt: Point, lPrivate: u32 }
#[repr(C)]
struct WndClassW {
    style: u32,
    lpfnWndProc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: Handle,
    hIcon: Handle,
    hCursor: Handle,
    hbrBackground: Handle,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
}
#[repr(C)]
struct OpenFileNameW {
    lStructSize: u32,
    hwndOwner: Hwnd,
    hInstance: Handle,
    lpstrFilter: *const u16,
    lpstrCustomFilter: *mut u16,
    nMaxCustFilter: u32,
    nFilterIndex: u32,
    lpstrFile: *mut u16,
    nMaxFile: u32,
    lpstrFileTitle: *mut u16,
    nMaxFileTitle: u32,
    lpstrInitialDir: *const u16,
    lpstrTitle: *const u16,
    Flags: u32,
    nFileOffset: u16,
    nFileExtension: u16,
    lpstrDefExt: *const u16,
    lCustData: isize,
    lpfnHook: *mut c_void,
    lpTemplateName: *const u16,
    pvReserved: *mut c_void,
    dwReserved: u32,
    FlagsEx: u32,
}
type Handle = *mut c_void;
type Hwnd = Handle;

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32,
        x: i32, y: i32, width: i32, height: i32, parent: Hwnd, menu: Handle,
        instance: Handle, param: *mut c_void) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize;
    fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn SendMessageW(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize;
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max: i32) -> i32;
    fn EnableWindow(hwnd: Hwnd, enable: i32) -> i32;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, title: *const u16, flags: u32) -> i32;
    fn GetSysColorBrush(index: i32) -> Handle;
    fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
}
#[link(name = "kernel32")]
unsafe extern "system" { fn GetModuleHandleW(name: *const u16) -> Handle; }
#[link(name = "gdi32")]
unsafe extern "system" { fn GetStockObject(index: i32) -> Handle; }
#[link(name = "comdlg32")]
unsafe extern "system" { fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> i32; }

fn wide(s: &str) -> Vec<u16> { OsStr::new(s).encode_wide().chain(Some(0)).collect() }
fn hwnd(slot: &AtomicIsize) -> Hwnd { slot.load(Ordering::Relaxed) as Hwnd }
fn set_text(target: Hwnd, text: &str) { unsafe { SetWindowTextW(target, wide(text).as_ptr()); } }
fn read_text(target: Hwnd) -> String {
    let mut buf = vec![0u16; 32768];
    let n = unsafe { GetWindowTextW(target, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize]).trim().to_owned()
}
fn create(parent: Hwnd, class: &str, title: &str, style: u32, x: i32, y: i32,
          w: i32, h: i32, id: usize) -> Hwnd {
    let c = wide(class); let t = wide(title);
    let control = unsafe { CreateWindowExW(0, c.as_ptr(), t.as_ptr(), WS_CHILD | WS_VISIBLE | style,
        x, y, w, h, parent, id as Handle, INSTANCE.load(Ordering::Relaxed) as Handle, std::ptr::null_mut()) };
    let font = unsafe { GetStockObject(17) };
    if !control.is_null() { unsafe { SendMessageW(control, WM_SETFONT, font as usize, 1); } }
    control
}
fn add_combo_text(combo: Hwnd, text: &str) {
    let t = wide(text);
    unsafe { SendMessageW(combo, CB_ADDSTRING, 0, t.as_ptr() as isize); }
}
fn selected(combo: Hwnd) -> usize { unsafe { SendMessageW(combo, CB_GETCURSEL, 0, 0).max(0) as usize } }
fn select(combo: Hwnd, n: usize) { unsafe { SendMessageW(combo, CB_SETCURSEL, n, 0); } }
fn checked(control: Hwnd) -> bool { unsafe { SendMessageW(control, BM_GETCHECK, 0, 0) as usize == BST_CHECKED } }
fn set_checked(control: Hwnd, yes: bool) { unsafe { SendMessageW(control, BM_SETCHECK, if yes { BST_CHECKED } else { 0 }, 0); } }
fn show_error(message: &str) {
    unsafe { MessageBoxW(hwnd(&MAIN), wide(message).as_ptr(), wide("VIctory Launcher").as_ptr(), MB_OK | MB_ICONERROR); }
}

fn app_root() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .ok_or_else(|| "Windows did not provide LOCALAPPDATA or APPDATA.".to_owned())?;
    Ok(base.join("VIctory"))
}
fn preferences_path() -> Result<PathBuf, String> { Ok(app_root()?.join("launcher-settings.txt")) }
fn load_preferences() -> [String; 5] {
    let Ok(path) = preferences_path() else { return Default::default(); };
    let Ok(text) = fs::read_to_string(path) else { return Default::default(); };
    let mut lines = text.lines().map(str::to_owned);
    [lines.next().unwrap_or_default(), lines.next().unwrap_or_default(),
     lines.next().unwrap_or_else(|| "series-x".into()), lines.next().unwrap_or_else(|| "0".into()),
     lines.next().unwrap_or_else(|| "0".into())]
}
fn save_preferences(exe: &str, fx: &str, console: &str, fsr: usize, ray: bool) -> Result<(), String> {
    let path = preferences_path()?;
    fs::create_dir_all(path.parent().ok_or("Cannot find settings folder.")?).map_err(|e| e.to_string())?;
    fs::write(path, format!("{exe}\n{fx}\n{console}\n{fsr}\n{}\n", usize::from(ray))).map_err(|e| e.to_string())
}
fn toml_quote(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch { '\\' => out.push_str("\\\\"), '"' => out.push_str("\\\""), '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"), c if c.is_control() => out.push(' '), c => out.push(c) }
    }
    out.push('"'); out
}
const EMBEDDED_RUNTIME: &[u8] = include_bytes!(env!("VICTORY_EMBEDDED_RUNTIME"));
const EMBEDDED_PLAY_SCRIPT: &[u8] = include_bytes!(env!("VICTORY_EMBEDDED_PLAY"));

fn write_config(bundle_root: &Path, exe: &Path, fx_dir: Option<&Path>) -> Result<PathBuf, String> {
    let root = app_root()?;
    let exe_dir = exe.parent().ok_or("The selected executable has no parent folder.")?;
    let cache = root.join("cache");
    let data = root.join("data");
    fs::create_dir_all(&root).map_err(|e| format!("Cannot create {}: {e}", root.display()))?;
    let mut text = format!("# Created by VIctory Launcher. Edit paths here if needed.\n\n[paths]\ngame_dir = {}\ncache_dir = {}\ndata_dir = {}\n",
        toml_quote(&exe_dir.to_string_lossy()), toml_quote(&cache.to_string_lossy()), toml_quote(&data.to_string_lossy()));
    if let Some(fx) = fx_dir { text.push_str(&format!("fidelityfx_dir = {}\n", toml_quote(&fx.to_string_lossy()))); }
    let config = bundle_root.join("victory.toml");
    fs::write(&config, text).map_err(|e| format!("Cannot write {}: {e}", config.display()))?;
    Ok(config)
}
fn fnv64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in bytes { hash ^= u64::from(*byte); hash = hash.wrapping_mul(0x100000001b3); }
    hash
}
fn stage_bundle() -> Result<(PathBuf, PathBuf), String> {
    let root = app_root()?;
    let id = fnv64(EMBEDDED_RUNTIME) ^ fnv64(EMBEDDED_PLAY_SCRIPT).rotate_left(23);
    let bundle = root.join(format!("bundle-{id:016x}"));
    let scripts = bundle.join("scripts");
    let runtime = bundle.join("target").join("diag");
    fs::create_dir_all(&scripts).map_err(|e| format!("Cannot create {}: {e}", scripts.display()))?;
    fs::create_dir_all(&runtime).map_err(|e| format!("Cannot create {}: {e}", runtime.display()))?;
    let binary = runtime.join("victory.exe");
    let script = scripts.join("play.ps1");
    if !binary.is_file() { fs::write(&binary, EMBEDDED_RUNTIME).map_err(|e| format!("Cannot extract embedded runtime: {e}"))?; }
    if !script.is_file() { fs::write(&script, EMBEDDED_PLAY_SCRIPT).map_err(|e| format!("Cannot extract embedded play script: {e}"))?; }
    Ok((bundle, script))
}
fn launch() -> Result<String, String> {
    let game_text = read_text(hwnd(&EXE_EDIT));
    let exe = PathBuf::from(game_text);
    if !exe.is_file() || !exe.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
        return Err("Choose an existing game .exe file.".into());
    }
    let series_s = selected(hwnd(&CONSOLE_BOX)) == 1;
    let console = if series_s { "series-s" } else { "series-x" };
    let fsr = if series_s { 0 } else { selected(hwnd(&FSR_BOX)) };
    let ray = checked(hwnd(&RAY_CHECK));
    let fx_text = read_text(hwnd(&FX_EDIT));
    let fx_dir = if fsr > 0 {
        let dir = PathBuf::from(&fx_text);
        if !dir.join("amd_fidelityfx_upscaler_dx12.dll").is_file() {
            return Err("For FSR, select the signedbin folder containing amd_fidelityfx_upscaler_dx12.dll.".into());
        }
        Some(dir)
    } else { None };
    let (bundle, script) = stage_bundle()?;
    let config = write_config(&bundle, &exe, fx_dir.as_deref())?;
    save_preferences(&exe.to_string_lossy(), fx_text.trim(), console, fsr, ray)?;
    let root = app_root()?;
    let log_path = root.join("launcher.log");
    let log = File::create(&log_path).map_err(|e| format!("Cannot write launch log: {e}"))?;
    let stderr = log.try_clone().map_err(|e| e.to_string())?;
    let mut command = Command::new("powershell.exe");
    command.arg("-NoLogo").arg("-NoProfile").arg("-NonInteractive")
        .arg("-WindowStyle").arg("Hidden").arg("-ExecutionPolicy").arg("Bypass")
        .arg("-File").arg(&script).arg("-Exe").arg(&exe).arg("-Build").arg("diag")
        .arg("-Console").arg(console)
        .current_dir(&bundle).stdout(Stdio::from(log)).stderr(Stdio::from(stderr))
        .creation_flags(CREATE_NO_WINDOW);
    if ray { command.arg("-RayTracing"); }
    if fsr > 0 {
        let preset = match fsr { 1 => "quality", 2 => "balanced", _ => "performance" };
        command.arg("-Fsr4K").arg(preset);
    }
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("VICTORY_") { command.env_remove(key); }
    }
    command.env("VICTORY_CONFIG", &config);
    command.spawn().map_err(|e| format!("Could not start embedded play.ps1: {e}"))?;
    Ok(format!("Started in {console} mode.\nConfig: {}\nLog: {}", config.display(), log_path.display()))
}fn pick_file(owner: Hwnd, title: &str, filter: &str) -> Option<String> {
    let mut file = vec![0u16; 32768];
    let filter = wide(filter);
    let title = wide(title);
    let mut ofn = OpenFileNameW {
        lStructSize: std::mem::size_of::<OpenFileNameW>() as u32, hwndOwner: owner,
        hInstance: std::ptr::null_mut(), lpstrFilter: filter.as_ptr(), lpstrCustomFilter: std::ptr::null_mut(),
        nMaxCustFilter: 0, nFilterIndex: 1, lpstrFile: file.as_mut_ptr(), nMaxFile: file.len() as u32,
        lpstrFileTitle: std::ptr::null_mut(), nMaxFileTitle: 0, lpstrInitialDir: std::ptr::null(),
        lpstrTitle: title.as_ptr(), Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        nFileOffset: 0, nFileExtension: 0, lpstrDefExt: std::ptr::null(), lCustData: 0,
        lpfnHook: std::ptr::null_mut(), lpTemplateName: std::ptr::null(), pvReserved: std::ptr::null_mut(),
        dwReserved: 0, FlagsEx: 0,
    };
    if unsafe { GetOpenFileNameW(&mut ofn) } != 0 {
        let n = file.iter().position(|c| *c == 0).unwrap_or(file.len());
        Some(String::from_utf16_lossy(&file[..n]))
    } else { None }
}
fn set_combo(combo: Hwnd, values: &[&str], selected_index: usize) {
    for value in values { add_combo_text(combo, value); }
    select(combo, selected_index.min(values.len().saturating_sub(1)));
}
fn update_profile_controls() {
    let is_x = selected(hwnd(&CONSOLE_BOX)) == 0;
    unsafe { EnableWindow(hwnd(&FSR_BOX), i32::from(is_x)); }
    if !is_x { select(hwnd(&FSR_BOX), 0); }
}
unsafe extern "system" fn window_proc(window: Hwnd, message: u32, wp: usize, lp: isize) -> isize {
    match message {
        WM_CREATE => {
            MAIN.store(window as isize, Ordering::Relaxed);
            create(window, "STATIC", "Select the game executable and launch profile.", WS_VISIBLE, 20, 14, 610, 24, 0);
            create(window, "STATIC", "Game executable (.exe)", WS_VISIBLE, 20, 48, 300, 20, 0);
            let exe = create(window, "EDIT", "", WS_TABSTOP | ES_AUTOHSCROLL, 20, 70, 520, 26, ID_EXE);
            EXE_EDIT.store(exe as isize, Ordering::Relaxed);
            create(window, "BUTTON", "Browse...", WS_TABSTOP, 550, 70, 120, 26, ID_BROWSE_EXE);
            create(window, "STATIC", "AMD FidelityFX signedbin folder (optional; required for FSR)", WS_VISIBLE, 20, 107, 600, 20, 0);
            let fx = create(window, "EDIT", "", WS_TABSTOP | ES_AUTOHSCROLL, 20, 129, 520, 26, ID_FX);
            FX_EDIT.store(fx as isize, Ordering::Relaxed);
            create(window, "BUTTON", "Browse DLL...", WS_TABSTOP, 550, 129, 120, 26, ID_BROWSE_FX);
            create(window, "STATIC", "Console profile", WS_VISIBLE, 20, 173, 180, 20, 0);
            let console = create(window, "COMBOBOX", "", WS_TABSTOP | CBS_DROPDOWNLIST | WS_VSCROLL, 20, 195, 190, 200, ID_CONSOLE);
            CONSOLE_BOX.store(console as isize, Ordering::Relaxed);
            create(window, "STATIC", "FSR 4K preset (Series X only)", WS_VISIBLE, 235, 173, 280, 20, 0);
            let fsr = create(window, "COMBOBOX", "", WS_TABSTOP | CBS_DROPDOWNLIST | WS_VSCROLL, 235, 195, 205, 150, ID_FSR);
            FSR_BOX.store(fsr as isize, Ordering::Relaxed);
            let ray = create(window, "BUTTON", "Ray tracing", WS_TABSTOP | BS_AUTOCHECKBOX, 470, 196, 150, 24, ID_RAY);
            RAY_CHECK.store(ray as isize, Ordering::Relaxed);
            create(window, "STATIC", "The launcher writes victory.toml under %LOCALAPPDATA%\\VIctory and keeps cache/data there.", WS_VISIBLE, 20, 243, 650, 36, 0);
            let launch_button = create(window, "BUTTON", "Save settings and launch", WS_TABSTOP, 20, 295, 205, 38, ID_LAUNCH);
            let status = create(window, "STATIC", "Choose an executable to begin.", WS_VISIBLE, 245, 296, 425, 48, 0);
            STATUS.store(status as isize, Ordering::Relaxed);
            set_combo(console, &["Series X", "Series S"], 0);
            let prefs = load_preferences();
            if !prefs[0].is_empty() { set_text(exe, &prefs[0]); }
            if !prefs[1].is_empty() { set_text(fx, &prefs[1]); }
            select(console, if prefs[2] == "series-s" { 1 } else { 0 });
            let fsr_index = prefs[3].parse::<usize>().unwrap_or(0).min(3);
            set_combo(fsr, &["Off", "Quality", "Balanced", "Performance"], fsr_index);
            set_checked(ray, prefs[4] == "1");
            update_profile_controls();
            let font = unsafe { GetStockObject(17) };
            unsafe { SendMessageW(launch_button, WM_SETFONT, font as usize, 1); }
            0
        }
        WM_COMMAND => {
            let id = wp & 0xffff;
            let notification = (wp >> 16) & 0xffff;
            if id == ID_CONSOLE && notification == CBN_SELCHANGE { update_profile_controls(); return 0; }
            if id == ID_BROWSE_EXE {
                if let Some(path) = pick_file(window, "Select the game executable", "Executable files\0*.exe\0All files\0*.*\0") {
                    let exe = PathBuf::from(path);
                    set_text(hwnd(&EXE_EDIT), &exe.to_string_lossy());
                }
                return 0;
            }
            if id == ID_BROWSE_FX {
                if let Some(path) = pick_file(window, "Select amd_fidelityfx_upscaler_dx12.dll", "FidelityFX upscaler DLL\0amd_fidelityfx_upscaler_dx12.dll\0DLL files\0*.dll\0All files\0*.*\0") {
                    if let Some(parent) = Path::new(&path).parent() { set_text(hwnd(&FX_EDIT), &parent.to_string_lossy()); }
                }
                return 0;
            }
            if id == ID_LAUNCH {
                match launch() {
                    Ok(msg) => set_text(hwnd(&STATUS), &msg),
                    Err(msg) => show_error(&msg),
                }
                return 0;
            }
            0
        }
        WM_DESTROY => { unsafe { PostQuitMessage(0); } 0 }
        _ => unsafe { DefWindowProcW(window, message, wp, lp) },
    }
}
#[link(name = "user32")]
unsafe extern "system" { fn PostQuitMessage(exit_code: i32); }

fn main() {
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        INSTANCE.store(instance as isize, Ordering::Relaxed);
        let class_name = wide("VIctoryLauncherWindow");
        let title = wide("VIctory Launcher");
        let class = WndClassW { style: 0x0001 | 0x0002, lpfnWndProc: Some(window_proc), cbClsExtra: 0,
            cbWndExtra: 0, hInstance: instance, hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), 32512usize as *const u16),
            hbrBackground: GetSysColorBrush(5), lpszMenuName: std::ptr::null(), lpszClassName: class_name.as_ptr() };
        if RegisterClassW(&class) == 0 { return; }
        let window = CreateWindowExW(0, class_name.as_ptr(), title.as_ptr(), WS_OVERLAPPEDWINDOW,
            120, 120, 710, 390, std::ptr::null_mut(), std::ptr::null_mut(), instance, std::ptr::null_mut());
        if window.is_null() { return; }
        ShowWindow(window, SW_SHOW); UpdateWindow(window);
        let mut msg = Msg { hwnd: std::ptr::null_mut(), message: 0, wParam: 0, lParam: 0, time: 0, pt: Point { x: 0, y: 0 }, lPrivate: 0 };
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
    }
}
