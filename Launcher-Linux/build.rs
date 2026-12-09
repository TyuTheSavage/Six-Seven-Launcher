use std::env;

fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    println!("cargo:rerun-if-changed=src/runtime.rs");
    println!("cargo:rerun-if-env-changed=LARP_BUILD_RELEASE_TAG");
    println!("cargo:rerun-if-env-changed=LARP_BUILD_SOURCE_COMMIT");

    let release_tag = env::var("LARP_BUILD_RELEASE_TAG").unwrap_or_else(|_| "local".into());
    let source_commit = env::var("LARP_BUILD_SOURCE_COMMIT").unwrap_or_else(|_| "unknown".into());
    let short_commit = source_commit.get(..7).unwrap_or("unknown");
    println!("cargo:rustc-env=LARP_RELEASE_TAG={release_tag}");
    println!("cargo:rustc-env=LARP_SOURCE_COMMIT_SHORT={short_commit}");
}
