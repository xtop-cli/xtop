use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub(crate) fn manifest_json(name: &str, runtime: &str, entry: &str) -> String {
    format!(
        r#"{{
  "manifest_version": 1,
  "name": "{name}",
  "version": "0.1.0",
  "description": "Demo layer for tests",
  "kind": "layer",
  "runtime": "{runtime}",
  "entry": "{entry}",
  "sdk_version": "0.0.1",
  "min_xtop_version": "0.1.3",
  "commands": [
    {{
      "name": "ping",
      "description": "Ping the layer",
      "usage": "xtop {name} ping",
      "flags": [
        {{ "name": "json", "description": "Print JSON output", "takes_value": false }}
      ]
    }},
    {{ "name": "fail", "description": "Fail with exit code 3" }}
  ],
  "actions": [
    {{ "id": "refresh", "title": "Refresh view", "description": "Refresh", "keys": ["r"] }}
  ],
  "config": {{
    "fields": [
      {{
        "key": "interval",
        "label": "Interval",
        "description": "Refresh interval",
        "kind": "integer",
        "default": 5
      }}
    ]
  }},
  "state": ["selection"]
}}"#
    )
}

const RUN_SCRIPT: &str = r#"#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"operation":"describe"'*)
      printf '{"id":%s,"description":{"name":"demo","version":"0.1.0","kind":"layer","description":"Demo layer for tests","usage":"xtop demo","commands":[],"actions":[],"config":{"fields":[]},"state":[]}}\n' "$id" ;;
    *'"operation":"render"'*)
      printf '{"id":%s,"scene":{"version":1,"root":{"type":"text","spans":[{"text":"hello layer"}],"wrap":false}}}\n' "$id" ;;
    *'"operation":"shutdown"'*)
      printf '{"id":%s}\n' "$id"; exit 0 ;;
    *'"command":"ping"'*)
      printf '{"id":%s,"stdout":"pong\\n"}\n' "$id" ;;
    *'"command":"fail"'*)
      printf '{"id":%s,"exit_code":3,"stderr":"nope\\n"}\n' "$id" ;;
    *)
      printf '{"id":%s,"stdout":"ok\\n"}\n' "$id" ;;
  esac
done
"#;

pub(crate) fn make_layer(dir: &Path, name: &str) -> PathBuf {
    fs::create_dir_all(dir).expect("create layer dir");
    fs::write(
        dir.join("xtop-layer.json"),
        manifest_json(name, "native", "run"),
    )
    .expect("write manifest");
    let entry = dir.join("run");
    fs::write(&entry, RUN_SCRIPT).expect("write run script");
    fs::set_permissions(&entry, fs::Permissions::from_mode(0o755)).expect("chmod run");
    dir.to_path_buf()
}

pub(crate) fn make_wasm_layer(dir: &Path, name: &str) -> PathBuf {
    fs::create_dir_all(dir).expect("create wasm layer dir");
    fs::write(
        dir.join("xtop-layer.json"),
        manifest_json(name, "wasm", "demo.wasm"),
    )
    .expect("write wasm manifest");
    fs::write(dir.join("demo.wasm"), b"\0asm\x01\0\0\0").expect("write wasm module");
    dir.to_path_buf()
}
