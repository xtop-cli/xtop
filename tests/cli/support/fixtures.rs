use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
use super::config::config_root;

#[cfg(target_os = "linux")]
use std::fs;
#[cfg(target_os = "linux")]
use std::os::unix::fs::PermissionsExt;

/// Resolve a directory under `tests/fixtures`.
pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Install a fake native wasm provider layer under the test config dir.
#[cfg(target_os = "linux")]
pub fn wasm_provider_fixture(config_home: &Path) -> PathBuf {
    let layer = config_root(config_home).join("layers/wasm");
    fs::create_dir_all(&layer).expect("create provider layer dir");
    fs::write(
        layer.join("xtop-layer.json"),
        r#"{
  "manifest_version": 1,
  "name": "wasm",
  "version": "0.1.0",
  "description": "Fake wasm provider",
  "kind": "layer",
  "runtime": "native",
  "entry": "run",
  "sdk_version": "0.0.1",
  "min_xtop_version": "0.1.3",
  "provides": ["wasm"],
  "guest_runtime": {
    "id": "wasm",
    "protocol": 1,
    "extensions": ["wasm"],
    "magic_hex": "0061736d"
  }
}"#,
    )
    .expect("write provider manifest");
    let run = layer.join("run");
    fs::write(
        &run,
        r#"#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"shutdown"'*)
      printf '{"id":%s,"result":null}\n' "$id" ;;
    *'"type":"manifest"'*)
      printf '{"id":%s,"result":{"type":"manifest","manifest":{"name":"widget-fixture","version":"0.1.0","max_processes":7}}}\n' "$id" ;;
    *'"type":"render"'*)
      printf '{"id":%s,"result":{"type":"draw","ops":[]}}\n' "$id" ;;
    *'"kind":"layer"'*'"operation":"command"'*)
      printf '{"id":%s,"result":{"id":0,"stdout":"wasm-pong\\n"}}\n' "$id" ;;
    *'"kind":"plugin"'*)
      printf '{"id":%s,"result":{"id":0,"result":"wasm-ok"}}\n' "$id" ;;
    *)
      printf '{"id":%s,"result":null}\n' "$id" ;;
  esac
done
"#,
    )
    .expect("write provider script");
    fs::set_permissions(&run, fs::Permissions::from_mode(0o755))
        .expect("make provider script executable");
    run
}
