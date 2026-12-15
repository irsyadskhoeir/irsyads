use std::{env, path::PathBuf, process::Command};

fn main() {
    if env::var_os("CARGO_FEATURE_STAGING").is_none() {
        return;
    }
    println!("cargo:rerun-if-changed=cloudflare/content.mjs");
    println!("cargo:rerun-if-changed=src/about");
    println!("cargo:rerun-if-changed=src/cv");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"))
        .join("public-content");
    let status = Command::new("node")
        .arg("cloudflare/content.mjs")
        .arg(output)
        .status()
        .expect("run the portfolio content preparation");
    assert!(status.success(), "portfolio content preparation failed");
}
