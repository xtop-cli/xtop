use std::sync::{Arc, Mutex};

use super::super::host::WasmWidgetPlugin;
use super::fake_host::FakeHost;
use super::fake_session::{scripted_launcher, Counters, FakeSession, Launch};
use super::fixtures::{context, draw_text, temp_path};
use crate::core::plugins::runtime::Plugin;

#[test]
fn reload_failure_keeps_the_previous_host() {
    let path = temp_path("reload-fail");
    std::fs::write(&path, b"wasm").unwrap();
    let counters = Arc::new(Mutex::new(Counters::default()));
    let mut plugin = WasmWidgetPlugin::load_with(
        &path,
        scripted_launcher(vec![
            Launch::Session(Box::new(FakeSession::new(
                "stable-widget",
                "stable",
                counters.clone(),
            ))),
            Launch::Fail("new host did not start".to_string()),
        ]),
    )
    .unwrap();
    let mut host = FakeHost::new();

    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    let result = {
        let mut ctx = context(&mut host);
        plugin.execute(&mut ctx, "reload", "").unwrap()
    };
    assert_eq!(result, r#"{"reload":"requested"}"#);
    assert_eq!(counters.lock().unwrap().shutdowns, 0);

    let status = {
        let mut ctx = context(&mut host);
        plugin.execute(&mut ctx, "status", "").unwrap()
    };
    let status: serde_json::Value = serde_json::from_str(&status).unwrap();
    assert!(status["last_error"]
        .as_str()
        .unwrap()
        .contains("reload failed"));

    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    assert_eq!(draw_text(&mut plugin, &mut host), "stable");

    let _ = std::fs::remove_file(&path);
}
