use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    let launcher_dir = manifest.parent().expect("Launcher folder");
    let workspace = launcher_dir.parent().expect("workspace folder");
    let repo = if workspace.join("target/diag/victory.exe").is_file() {
        workspace.to_path_buf()
    } else {
        workspace.join("VIctory-Belobug-AMD")
    };
    let runtime = repo.join("target/diag/victory.exe");
    let play = repo.join("scripts/play.ps1");
    let icon = launcher_dir.join("icon.ico");
    let resource = launcher_dir.join("icon.rc");
    for path in [&runtime, &play, &icon, &resource] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    assert!(runtime.is_file(), "missing prebuilt runtime: {}", runtime.display());
    assert!(play.is_file(), "missing play.ps1: {}", play.display());
    assert!(icon.is_file(), "missing launcher icon: {}", icon.display());

    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let embedded_runtime = out.join("embedded-victory.exe");
    let embedded_play = out.join("embedded-play.ps1");
    fs::copy(&runtime, &embedded_runtime).expect("copy runtime into launcher build");
    fs::copy(&play, &embedded_play).expect("copy play.ps1 into launcher build");
    println!("cargo:rustc-env=VICTORY_EMBEDDED_RUNTIME={}", embedded_runtime.display());
    println!("cargo:rustc-env=VICTORY_EMBEDDED_PLAY={}", embedded_play.display());

    let res = out.join("launcher-icon.res");
    let rc = find_rc().expect("Windows SDK resource compiler rc.exe was not found");
    let status = Command::new(rc)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res)
        .arg("icon.rc")
        .current_dir(launcher_dir)
        .status()
        .expect("failed to run rc.exe");
    assert!(status.success(), "rc.exe failed to compile icon.rc");
    println!("cargo:rustc-link-arg={}", res.display());
}

fn find_rc() -> Option<PathBuf> {
    if let Some(pf86) = env::var_os("ProgramFiles(x86)") {
        let sdk_bin = PathBuf::from(pf86).join("Windows Kits").join("10").join("bin");
        if let Ok(versions) = fs::read_dir(sdk_bin) {
            let mut versions: Vec<_> = versions.flatten().map(|e| e.path()).collect();
            versions.sort();
            for version in versions.into_iter().rev() {
                let candidate = version.join("x64").join("rc.exe");
                if candidate.is_file() { return Some(candidate); }
            }
        }
    }
    Some(PathBuf::from("rc.exe"))
}
