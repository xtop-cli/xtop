use std::sync::{Arc, Mutex};

use super::super::host::WasmWidgetPlugin;
use super::fake_host::FakeHost;
use super::fake_session::{scripted_launcher, Counters, FakeSession, Launch};
use super::fixtures::{context, draw_text, temp_path};
use crate::core::plugins::runtime::Plugin;

#[test]
fn reload_requests_the_new_manifest_before_switching() {
    let path = temp_path("reload");
    std::fs::write(&path, b"wasm").unwrap();
    let first = Arc::new(Mutex::new(Counters::default()));
    let second = Arc::new(Mutex::new(Counters::default()));
    let mut plugin = WasmWidgetPlugin::load_with(
        &path,
        scripted_launcher(vec![
            Launch::Session(Box::new(FakeSession::new(
                "reload-widget",
                "old",
                first.clone(),
            ))),
            Launch::Session(Box::new(FakeSession::new(
                "reload-widget",
                "new",
                second.clone(),
            ))),
        ]),
    )
    .unwrap();
    let mut host = FakeHost::new();

    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    assert_eq!(draw_text(&mut plugin, &mut host), "old");

    let result = {
        let mut ctx = context(&mut host);
        plugin.execute(&mut ctx, "reload", "").unwrap()
    };
    assert_eq!(result, r#"{"reload":"requested"}"#);
    assert_eq!(first.lock().unwrap().shutdowns, 1);

    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    assert_eq!(draw_text(&mut plugin, &mut host), "new");

    let _ = std::fs::remove_file(&path);
}
