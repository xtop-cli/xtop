use std::fs;

use crate::support::{temp_dir, xtop};

#[test]
fn addon_list_and_path_cover_external_assets() {
    let dir = temp_dir("xtop-addon");
    let list = xtop()
        .env("XDG_CONFIG_HOME", &dir)
        .args(["addon", "list"])
        .output()
        .expect("run addon list");
    assert!(list.status.success());
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(list.contains("themes:"));
    assert!(list.contains("layouts:"));
    assert!(list.contains("Base"));

    let path = xtop()
        .env("XDG_CONFIG_HOME", &dir)
        .args(["addon", "path"])
        .output()
        .expect("run addon path");
    assert!(path.status.success());
    let path = String::from_utf8_lossy(&path.stdout);
    assert!(path.contains("themes:"));
    assert!(path.contains("layouts:"));
    let _ = fs::remove_dir_all(&dir);
}
