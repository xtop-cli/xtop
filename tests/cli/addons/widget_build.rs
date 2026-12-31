use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::support::{config_root, fixture, temp_dir, with_config_dir, xtop};

#[test]
fn widget_wasm_source_builds_the_wasm_target_and_prefers_the_entrypoint_stem() {
    let dir = temp_dir("xtop-addon-widget-build");
    let config_home = dir.join("config");
    let source = dir.join("source");
    let bin = dir.join("bin");
    fs::create_dir_all(&source).expect("create source");
    fs::create_dir_all(&bin).expect("create fake bin");
    let wasm = fixture("addon-widget").join("widget.wasm");

    fs::write(
        source.join("manifest.json"),
        r#"{
  "schema": 1,
  "id": "source-widget",
  "name": "Source Widget",
  "version": "0.1.0",
  "kind": "widget",
  "protocol": "wasm_v1",
  "entrypoint": "demo.wasm"
}"#,
    )
    .expect("write manifest");
    fs::write(
        source.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("write cargo manifest");

    let cargo = bin.join("cargo");
    fs::write(
        &cargo,
        r#"#!/bin/sh
set -eu
printf '%s\n' "$*" > cargo-args.txt
mkdir -p target/wasm32-unknown-unknown/release
printf 'other' > target/wasm32-unknown-unknown/release/other.wasm
cp "$XTOP_TEST_WASM" target/wasm32-unknown-unknown/release/demo.wasm
"#,
    )
    .expect("write fake cargo");
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755))
        .expect("make fake cargo executable");

    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let install = with_config_dir(xtop(), &config_home)
        .env("PATH", path)
        .env("XTOP_TEST_WASM", &wasm)
        .args(["addon", "install", "--source"])
        .arg(&source)
        .output()
        .expect("run widget source build install");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let args = fs::read_to_string(source.join("cargo-args.txt")).expect("read cargo args");
    assert!(args.contains("--target wasm32-unknown-unknown"));
    let installed = config_root(&config_home).join("widget/source-widget/demo.wasm");
    assert_eq!(
        fs::read(&installed).expect("read installed module"),
        fs::read(&wasm).expect("read fixture module")
    );

    let _ = fs::remove_dir_all(&dir);
}
