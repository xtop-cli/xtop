//! Configuration and installation-report tests.

use std::fs;

use crate::support::{temp_dir, xtop};

#[test]
fn config_get_set_list_and_reset_work() {
    let dir = temp_dir("xtop-config");
    let run = |args: &[&str]| {
        xtop()
            .env("XDG_CONFIG_HOME", &dir)
            .args(args)
            .output()
            .expect("run config command")
    };
    assert!(run(&["config", "set", "theme", "x"]).status.success());
    assert!(run(&["config", "set", "alerts.cpu_high", "80"])
        .status
        .success());
    let get = run(&["config", "get", "alerts.cpu_high"]);
    assert!(get.status.success());
    assert_eq!(String::from_utf8_lossy(&get.stdout).trim(), "80.0");
    let list = run(&["config", "list"]);
    assert!(list.status.success());
    let value: serde_json::Value = serde_json::from_slice(&list.stdout).expect("config JSON");
    assert_eq!(value["theme"], "x");
    assert_eq!(value["alerts"]["cpu_high"], 80.0);
    let reset = run(&["config", "reset", "--yes"]);
    assert!(reset.status.success());
    let get = run(&["config", "get", "alerts.cpu_high"]);
    assert_eq!(String::from_utf8_lossy(&get.stdout).trim(), "90.0");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn info_and_doctor_report_the_local_installation() {
    let dir = temp_dir("xtop-info");
    let info = xtop()
        .env("XDG_CONFIG_HOME", &dir)
        .args(["info", "--json"])
        .output()
        .expect("run info");
    assert!(info.status.success());
    let value: serde_json::Value = serde_json::from_slice(&info.stdout).expect("info JSON");
    assert_eq!(value["version"], env!("CARGO_PKG_VERSION"));
    assert!(value["paths"].is_object());
    assert!(value["features"].is_array());

    let doctor = xtop()
        .env("XDG_CONFIG_HOME", &dir)
        .args(["doctor", "--json"])
        .output()
        .expect("run doctor");
    assert!(doctor.status.success());
    let value: serde_json::Value = serde_json::from_slice(&doctor.stdout).expect("doctor JSON");
    assert_eq!(value["ok"], true);
    assert!(value["checks"].is_array());
    let _ = fs::remove_dir_all(&dir);
}
