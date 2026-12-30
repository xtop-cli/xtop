use std::fs;

use crate::support::{temp_dir, xtop};

use super::super::support::make_layer;

#[test]
fn layer_help_and_command_dispatch_work() {
    let root = temp_dir("xtop-layer-commands");
    let config = root.join("config");
    let source = make_layer(&root.join("source"), "demo");
    let install = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["layer", "install"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(install.status.success());

    let help = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["demo", "--help"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let text = String::from_utf8_lossy(&help.stdout);
    assert!(text.contains("xtop demo - Demo layer for tests"));
    assert!(text.contains("Commands:"));
    assert!(text.contains("ping"));
    assert!(text.contains("Actions:"));
    assert!(text.contains("refresh"));
    assert!(text.contains("Config"));
    assert!(text.contains("interval"));
    assert!(text.contains("-h, --help"));

    let command_help = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["demo", "ping", "--help"])
        .output()
        .unwrap();
    assert!(command_help.status.success());
    let text = String::from_utf8_lossy(&command_help.stdout);
    assert!(text.contains("xtop demo ping - Ping the layer"));
    assert!(text.contains("--json"));
    assert!(text.contains("Show this help"));

    let ping = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["demo", "ping"])
        .output()
        .unwrap();
    assert!(ping.status.success());
    assert_eq!(String::from_utf8_lossy(&ping.stdout), "pong\n");

    let fail = xtop()
        .env("XDG_CONFIG_HOME", &config)
        .args(["demo", "fail"])
        .output()
        .unwrap();
    assert_eq!(fail.status.code(), Some(3));
    assert_eq!(String::from_utf8_lossy(&fail.stderr), "nope\n");

    for args in [
        vec!["layer", "--help"],
        vec!["layer", "install", "--help"],
        vec!["layer", "list", "--help"],
        vec!["layer", "use", "--help"],
        vec!["layer", "remove", "--help"],
        vec!["layer", "info", "--help"],
        vec!["layer", "run", "--help"],
        vec!["layer", "config", "--help"],
    ] {
        let out = xtop()
            .env("XDG_CONFIG_HOME", &config)
            .args(&args)
            .output()
            .unwrap();
        assert!(out.status.success(), "args: {args:?}");
        assert!(!out.stdout.is_empty(), "args: {args:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains("xtop layer"));
    }
    let _ = fs::remove_dir_all(&root);
}
