use std::fs;

use crate::support::{temp_dir, xtop};

use super::super::support::make_layer;

#[test]
fn layer_config_get_set_reset() {
    let root = temp_dir("xtop-layer-config");
    let config = root.join("config");
    let source = make_layer(&root.join("source"), "demo");
    let install = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["layer", "install"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(install.status.success());

    let show = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["layer", "config", "demo"])
        .output()
        .unwrap();
    assert!(show.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&show.stdout).unwrap();
    assert_eq!(parsed["interval"], 5);

    let set = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["layer", "config", "demo", "set", "interval", "9"])
        .output()
        .unwrap();
    assert!(set.status.success());
    let get = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["layer", "config", "demo", "get", "interval"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&get.stdout).trim(), "9");
    assert!(config.join("xtop/layers/demo/config.json").is_file());

    let reset = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["layer", "config", "demo", "reset"])
        .output()
        .unwrap();
    assert!(reset.status.success());
    let get = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["layer", "config", "demo", "get", "interval"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&get.stdout).trim(), "5");
    let _ = fs::remove_dir_all(&root);
}
