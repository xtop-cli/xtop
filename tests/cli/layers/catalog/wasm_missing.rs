use std::fs;

use crate::support::{temp_dir, xtop};

use super::super::support::make_wasm_layer;

#[test]
fn wasm_layer_without_provider_reports_install_hint() {
    let root = temp_dir("xtop-layer-wasm");
    let config = root.join("config");
    let source = make_wasm_layer(&root.join("source"), "wasmtest");
    let install = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["layer", "install"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );
    let out = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["wasmtest", "ping"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("no runtime provider for 'wasm'"),
        "{stderr}"
    );
    assert!(stderr.contains("xtop layer install wasm"), "{stderr}");
    let _ = fs::remove_dir_all(&root);
}
