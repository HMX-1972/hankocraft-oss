// Created by Gemini Neon
use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/hanko.ico");
    println!("cargo:rerun-if-changed=assets/app.rc");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if !Path::new("assets/hanko.ico").exists() || !Path::new("assets/app.rc").exists() {
        return;
    }

    let out_dir = env::var("OUT_DIR").unwrap();
    let res_path = Path::new(&out_dir).join("app_icon.res");

    // Windows SDK の rc.exe で .ico リソースをコンパイルし、.exe アイコンとして埋め込む
    let status = Command::new("rc.exe")
        .args([
            "/nologo",
            "/fo",
            res_path.to_str().unwrap(),
            "assets/app.rc",
        ])
        .status();

    if let Ok(st) = status {
        if st.success() && res_path.exists() {
            println!("cargo:rustc-link-arg-bin=hankocraft-oss={}", res_path.display());
        }
    }
}
