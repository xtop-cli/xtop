use std::fs;

use crate::support::{temp_dir, wasm_provider_fixture, with_config_dir, xtop};

use super::super::support::make_wasm_layer;

#[test]
fn wasm_layer_with_provider_routes_guest_request() {
    let root = temp_dir("xtop-layer-wasm-provider");
    let config = root.join("config");
    wasm_provider_fixture(&config);
    let source = make_wasm_layer(&root.join("source"), "wasmtest");
    let install = with_config_dir(xtop(), &config)
        .args(["layer", "install"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );
    let out = with_config_dir(xtop(), &config)
        .args(["wasmtest", "ping"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "wasm-pong\n");
    let _ = fs::remove_dir_all(&root);
}
