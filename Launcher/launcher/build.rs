use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    let launcher_dir = manifest.parent().expect("Launcher folder");
    let assets = [
        ("VICTORY_NVIDIA_RUNTIME", "VICTORY_EMBEDDED_NVIDIA_RUNTIME", "embedded-nvidia-victory.exe"),
        ("VICTORY_NVIDIA_PLAY", "VICTORY_EMBEDDED_NVIDIA_PLAY", "embedded-nvidia-play.ps1"),
    ];
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    for (source_env, embedded_env, file_name) in assets {
        println!("cargo:rerun-if-env-changed={source_env}");
        let source = PathBuf::from(env::var_os(source_env).unwrap_or_else(|| panic!("{source_env} must point to the compiled NVIDIA runtime or launch script")));
        println!("cargo:rerun-if-changed={}", source.display());
        let embedded = out.join(file_name);
        fs::copy(&source, &embedded).unwrap_or_else(|error| panic!("could not embed {}: {error}", source.display()));
        println!("cargo:rustc-env={embedded_env}={}", embedded.display());
    }

    let icon = launcher_dir.join("icon.ico");
    let resource = launcher_dir.join("icon.rc");
    println!("cargo:rerun-if-changed={}", icon.display());
    println!("cargo:rerun-if-changed={}", resource.display());
    assert!(icon.is_file(), "missing launcher icon: {}", icon.display());
    let res = out.join("launcher-icon.res");
    let rc = find_rc().expect("Windows SDK resource compiler rc.exe was not found");
    let status = Command::new(rc).arg("/nologo").arg("/fo").arg(&res).arg("icon.rc").current_dir(launcher_dir).status().expect("failed to run rc.exe");
    assert!(status.success(), "rc.exe failed to compile icon.rc");
    println!("cargo:rustc-link-arg={}", res.display());
}

fn find_rc() -> Option<PathBuf> {
    if let Some(pf86) = env::var_os("ProgramFiles(x86)") {
        let sdk_bin = PathBuf::from(pf86).join("Windows Kits").join("10").join("bin");
        if let Ok(versions) = fs::read_dir(sdk_bin) {
            let mut versions: Vec<_> = versions.flatten().map(|e| e.path()).collect(); versions.sort();
            for version in versions.into_iter().rev() { let candidate = version.join("x64").join("rc.exe"); if candidate.is_file() { return Some(candidate); } }
        }
    }
    Some(PathBuf::from("rc.exe"))
}
