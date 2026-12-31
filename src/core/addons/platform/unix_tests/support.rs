use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::core::addons::platform;

pub(super) fn temp_script(body: &str) -> (PathBuf, PathBuf) {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("xtop-host-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&dir).expect("create test dir");
    let path = dir.join("addon.sh");
    fs::write(&path, body).expect("write test addon");
    platform::ensure_executable(&path).expect("make test addon executable");
    (dir, path)
}

pub(super) fn script() -> (PathBuf, PathBuf) {
    temp_script(
        r#"#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed 's/.*"id":\([0-9]*\).*/\1/')
  printf '{"id":%s,"result":{"line":"ok"}}\n' "$id"
done
"#,
    )
}
