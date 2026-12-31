use std::fs;

use crate::support::{temp_dir, xtop};

#[test]
fn layout_check_validates_structure_and_exit_codes() {
    let dir = temp_dir("xtop-dev-layout-test");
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
