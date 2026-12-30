use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::support::{fixture, temp_dir, wasm_provider_fixture, xtop};

#[test]
fn widget_wasm_addon_installs_and_copies_the_module_without_exec_bits() {
    let dir = temp_dir("xtop-addon-widget");
    let config_home = dir.join("config");
    let source = fixture("addon-widget");

    let install = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "install", "--source"])
        .arg(&source)
        .output()
        .expect("run widget addon install");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let addon = config_home.join("xtop/widget/widget-fixture");
    assert!(addon.join("manifest.json").is_file());
    let module = addon.join("widget.wasm");
    assert!(module.is_file());
    let bytes = fs::read(&module).expect("read module");
    assert!(bytes.starts_with(b"\0asm"), "fixture must be a wasm module");
    assert!(bytes.len() > 8, "fixture must be a complete module");
    let mode = fs::metadata(&module)
        .expect("read module metadata")
        .permissions()
        .mode();
    assert_eq!(mode & 0o111, 0, "wasm modules are data, not executables");

    let list = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "list"])
        .output()
        .expect("run addon list");
    assert!(list.status.success());
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(list.contains("widgets:"));
    assert!(list.contains("widget-fixture"));

    wasm_provider_fixture(&config_home);
    let status = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "execute", "widget-fixture", "status"])
        .output()
        .expect("run the installed widget addon");
    assert!(
        status.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    let status: serde_json::Value = serde_json::from_slice(&status.stdout).expect("status is JSON");
    assert_eq!(status["name"], "widget-fixture");

    let remove = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "remove", "widget-fixture"])
        .output()
        .expect("run widget addon remove");
    assert!(remove.status.success());
    assert!(!addon.exists());

    let _ = fs::remove_dir_all(&dir);
}
