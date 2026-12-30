use std::sync::{Arc, Mutex};

use super::super::host::WasmWidgetPlugin;
use super::fake_host::FakeHost;
use super::fake_session::{scripted_launcher, Counters, FakeSession, Launch};
use super::fixtures::{context, draw_text, temp_path};
use crate::core::plugins::runtime::Plugin;

#[test]
fn ticks_cache_draws_and_keep_the_last_good_one() {
    let counters = Arc::new(Mutex::new(Counters::default()));
    let session = FakeSession::new("cache-widget", "first", counters.clone());
    let mut plugin = WasmWidgetPlugin::load_with(
        &temp_path("cache"),
        scripted_launcher(vec![Launch::Session(Box::new(session))]),
    )
    .unwrap();
    let mut host = FakeHost::new();

    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    assert_eq!(counters.lock().unwrap().renders, 1);
    assert_eq!(draw_text(&mut plugin, &mut host), "first");

    counters.lock().unwrap().fail = true;
    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    assert_eq!(draw_text(&mut plugin, &mut host), "first");

    let status = {
        let mut ctx = context(&mut host);
        plugin.execute(&mut ctx, "status", "").unwrap()
    };
    let status: serde_json::Value = serde_json::from_str(&status).unwrap();
    assert_eq!(status["ticks"], 2);
    assert_eq!(status["ops"], 1);
    assert_eq!(status["last_error"], "render failed");

    counters.lock().unwrap().fail = false;
    {
        let mut ctx = context(&mut host);
        plugin.on_tick(&mut ctx).unwrap();
    }
    let status = {
        let mut ctx = context(&mut host);
        plugin.execute(&mut ctx, "status", "").unwrap()
    };
    let status: serde_json::Value = serde_json::from_str(&status).unwrap();
    assert!(status["last_error"].is_null());
}
