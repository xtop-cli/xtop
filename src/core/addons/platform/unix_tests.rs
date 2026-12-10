//! Unix process-host tests.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use serde_json::json;

use crate::core::addons::effect::AddonEffect;
use crate::core::addons::host::ProcessHost;
use crate::core::addons::platform;

fn temp_script(body: &str) -> (PathBuf, PathBuf) {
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

fn script() -> (PathBuf, PathBuf) {
    temp_script(
        r#"#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed 's/.*"id":\([0-9]*\).*/\1/')
  printf '{"id":%s,"result":{"line":"ok"}}\n' "$id"
done
"#,
    )
}

#[test]
fn process_host_exchanges_json_lines() {
    let (dir, path) = script();
    let mut host = ProcessHost::new(path);
    let result = host
        .request("execute", json!({"action": "ping", "params": ""}))
        .expect("execute request");
    assert_eq!(result["line"], "ok");
    let tick = host
        .request("tick", json!({"tick": 1}))
        .expect("tick request");
    assert_eq!(tick["line"], "ok");
    drop(host);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn process_host_reports_a_missing_entrypoint() {
    let mut host = ProcessHost::new(PathBuf::from("/nonexistent/xtop-addon"));
    assert!(host.request("tick", json!(null)).is_err());
}

#[test]
fn effect_addon_applies_a_frame_patch() {
    let (dir, path) = temp_script(
        r#"#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed 's/.*"id":\([0-9]*\).*/\1/')
  printf '{"id":%s,"result":{"cells":[{"x":1,"y":0,"symbol":"X","fg":{"rgb":[255,0,0]},"bg":null,"modifiers":["Bold"]}]}}\n' "$id"
done
"#,
    );
    let mut effect = AddonEffect::new("test".to_string(), path);
    let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));
    buffer.content[0].set_symbol("A");
    buffer.content[1].set_symbol("B");
    effect.apply(&mut buffer);
    assert_eq!(buffer.content[1].symbol(), "X");
    assert_eq!(buffer.content[1].fg, Color::Rgb(255, 0, 0));
    assert!(buffer.content[1].modifier.contains(Modifier::BOLD));
    assert_eq!(buffer.content[0].symbol(), "A");
    drop(effect);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn effect_addon_timeout_skips_the_frame_without_blocking() {
    let (dir, path) = temp_script(
        r#"#!/bin/sh
while IFS= read -r line; do sleep 5; done
"#,
    );
    let mut effect = AddonEffect::new("slow".to_string(), path);
    let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));
    buffer.content[0].set_symbol("A");
    let before = buffer.clone();
    let started = Instant::now();
    effect.apply(&mut buffer);
    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(buffer, before);

    let started = Instant::now();
    effect.apply(&mut buffer);
    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(buffer, before);
    drop(effect);
    let _ = fs::remove_dir_all(dir);
}
