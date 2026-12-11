use std::{env, path::PathBuf};

fn main() {
    for key in [
        "SIXSEVEN_NVIDIA_BIN",
        "SIXSEVEN_AMD_BIN",
        "SIXSEVEN_INTEL_BIN",
        "SIXSEVEN_MINIXS_BIN",
        "SIXSEVEN_NVIDIA_TAG",
        "SIXSEVEN_AMD_TAG",
        "SIXSEVEN_INTEL_TAG",
        "SIXSEVEN_MINIXS_TAG",
    ] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    println!("cargo:rerun-if-changed=icon.ico");

    for key in [
        "SIXSEVEN_NVIDIA_BIN",
        "SIXSEVEN_AMD_BIN",
        "SIXSEVEN_INTEL_BIN",
        "SIXSEVEN_MINIXS_BIN",
    ] {
        let value = env::var_os(key).unwrap_or_else(|| panic!("{key} is required; run build.ps1"));
        let path = PathBuf::from(value)
            .canonicalize()
            .unwrap_or_else(|e| panic!("cannot resolve {key}: {e}"));
        if !path.is_file() {
            panic!("{key} is not a file: {}", path.display());
        }
        println!(
            "cargo:rustc-env={key}={}",
            path.to_string_lossy().replace('\\', "/")
        );
    }

    for key in [
        "SIXSEVEN_NVIDIA_TAG",
        "SIXSEVEN_AMD_TAG",
        "SIXSEVEN_INTEL_TAG",
        "SIXSEVEN_MINIXS_TAG",
    ] {
        let value = env::var(key).unwrap_or_else(|_| panic!("{key} is required; run build.ps1"));
        println!("cargo:rustc-env={key}={value}");
    }

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winres::WindowsResource::new();
        resource
            .set_icon("icon.ico")
            .set("FileDescription", "Six-Seven Launcher")
            .set("ProductName", "Six-Seven Launcher")
            .set("InternalName", "Six-Seven Launcher")
            .set("OriginalFilename", "Six-Seven Launcher.exe")
            .set("CompanyName", "TyuTheSavage")
            .set("LegalCopyright", "Copyright © TyuTheSavage")
            .set_version_info(winres::VersionInfo::FILEVERSION, 0x0004_0015_0000_0000)
            .set_version_info(winres::VersionInfo::PRODUCTVERSION, 0x0004_0015_0000_0000);
        resource
            .compile()
            .expect("failed to add the launcher icon/version resource");
    }
}
