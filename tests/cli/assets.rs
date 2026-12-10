//! External asset management tests (themes, layouts, addons, downloads).

use std::fs;

#[cfg(target_os = "linux")]
use crate::support::catalog_fixture;
use crate::support::{temp_dir, xtop};

#[cfg(target_os = "linux")]
#[test]
fn gen_config_creates_base_assets() {
    let dir = temp_dir("xtop-gen-config");
    let out = xtop()
        .env("XDG_CONFIG_HOME", &dir)
        .arg("--gen-config")
        .output()
        .expect("run --gen-config");
    assert!(out.status.success());
    assert!(dir.join("xtop/config.json").is_file());
    assert!(dir.join("xtop/themes/x.jsonc").is_file());
    assert!(dir.join("xtop/layouts/base.jsonc").is_file());
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(target_os = "linux")]
#[test]
fn config_download_installs_theme_from_a_local_catalog() {
    let dir = temp_dir("xtop-download");
    let catalog_path = catalog_fixture(&dir);

    let config_home = dir.join("config");
    let download = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .env("XTOP_CATALOG_URL", &catalog_path)
        .args(["theme", "download", "test-theme"])
        .output()
        .expect("run theme download");
    assert!(
        download.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&download.stderr)
    );
    assert!(config_home.join("xtop/themes/test-theme.jsonc").is_file());
    assert!(config_home.join("xtop/assets.json").is_file());

    let set = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["theme", "set", "test-theme"])
        .output()
        .expect("run theme set");
    assert!(
        set.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&set.stderr)
    );
    let config = fs::read_to_string(config_home.join("xtop/config.json")).expect("read config");
    assert!(config.contains("\"theme\": \"test-theme\""));

    let layout_download = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .env("XTOP_CATALOG_URL", &catalog_path)
        .args(["layout", "download", "Test Layout"])
        .output()
        .expect("run layout download");
    assert!(
        layout_download.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&layout_download.stderr)
    );
    assert!(config_home.join("xtop/layouts/test-layout.jsonc").is_file());

    let layout_set = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["layout", "set", "Test Layout"])
        .output()
        .expect("run layout set");
    assert!(
        layout_set.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&layout_set.stderr)
    );
    let config = fs::read_to_string(config_home.join("xtop/config.json")).expect("read config");
    assert!(config.contains("\"layout_name\": \"Test Layout\""));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn theme_and_layout_show_print_the_installed_model() {
    let theme = xtop()
        .args(["theme", "show", "x"])
        .output()
        .expect("run theme show");
    assert!(theme.status.success());
    let theme = String::from_utf8_lossy(&theme.stdout);
    assert!(theme.contains("name: x"));
    assert!(theme.contains("\"name\": \"x\""));

    let layout = xtop()
        .args(["layout", "show", "Base"])
        .output()
        .expect("run layout show");
    assert!(layout.status.success());
    let layout = String::from_utf8_lossy(&layout.stdout);
    assert!(layout.contains("name: Base"));
    assert!(layout.contains("\"name\": \"Base\""));
    assert!(layout.contains("\"widget\": \"base\""));
}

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
