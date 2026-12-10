//! Developer-tooling tests (plugins, widget packs, layout validation).

use std::fs;

use crate::support::{temp_dir, xtop};

#[test]
fn plugin_and_widget_list_read_the_kernel_wiring() {
    let plugins = xtop()
        .args(["plugin", "list"])
        .output()
        .expect("run plugin list");
    assert!(plugins.status.success());
    let plugins = String::from_utf8_lossy(&plugins.stdout);
    // The base build does not compile samurai in, so only require its
    // manifest entry when the opt-in addon feature is enabled.
    #[cfg(feature = "plugin-samurai")]
    assert!(plugins.contains("xtop-plugin-samurai"));
    #[cfg(not(feature = "plugin-samurai"))]
    assert!(plugins.contains("Plugins wired into the kernel"));

    let widgets = xtop()
        .args(["widget", "list"])
        .output()
        .expect("run widget list");
    assert!(widgets.status.success());
    let widgets = String::from_utf8_lossy(&widgets.stdout);
    assert!(widgets.contains("default (base pack, always on)"));
    assert!(!widgets.contains("blocks"));
}

#[test]
fn layout_check_validates_structure_and_exit_codes() {
    let dir = temp_dir("xtop-layout-test");
    fs::create_dir_all(&dir).expect("create temp dir");
    let valid = dir.join("valid.jsonc");
    let invalid = dir.join("invalid.jsonc");
    fs::write(
        &valid,
        r#"{
            // a widget leaf is a valid root
            "name": "CLI Test",
            "root": { "widget": "cpu", "size": "*" }
        }"#,
    )
    .expect("write valid layout");
    fs::write(&invalid, "{ invalid }").expect("write invalid layout");

    let ok = xtop()
        .args(["layout", "check", valid.to_str().unwrap()])
        .output()
        .expect("run valid layout check");
    assert!(ok.status.success());
    assert!(String::from_utf8_lossy(&ok.stdout).contains("is valid"));

    let bad = xtop()
        .args(["layout", "check", invalid.to_str().unwrap()])
        .output()
        .expect("run layout check");
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("INVALID"));

    let _ = fs::remove_dir_all(&dir);
}
