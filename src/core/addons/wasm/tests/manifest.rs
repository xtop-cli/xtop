use std::sync::{Arc, Mutex};

use super::super::discover;
use super::super::host::WasmWidgetPlugin;
use super::fake_session::{scripted_launcher, Counters, FakeSession, Launch};
use super::fixtures::temp_path;
use crate::core::plugins::runtime::{Plugin, PluginCapability};

#[test]
fn manifest_is_built_with_widget_capabilities() {
    let counters = Arc::new(Mutex::new(Counters::default()));
    let session = FakeSession::new("fake-widget", "hello", counters.clone());
    let plugin = WasmWidgetPlugin::load_with(
        &temp_path("manifest"),
        scripted_launcher(vec![Launch::Session(Box::new(session))]),
    )
    .unwrap();

    let manifest = plugin.manifest();
    assert_eq!(manifest.id, "fake-widget");
    assert_eq!(manifest.name, "fake-widget");
    assert_eq!(manifest.version, "1.2.3");
    assert_eq!(manifest.description, "fake widget");
    assert!(manifest
        .capabilities
        .contains(&PluginCapability::ReadSystemInfo));
    assert!(manifest
        .capabilities
        .contains(&PluginCapability::RenderWidgets));
    assert_eq!(plugin.max_processes, 7);

    drop(plugin);
    assert_eq!(counters.lock().unwrap().shutdowns, 1);
}

#[test]
fn discover_ignores_a_missing_directory() {
    let dir = temp_path("missing-dir");
    assert!(discover(&dir).is_empty());
}
