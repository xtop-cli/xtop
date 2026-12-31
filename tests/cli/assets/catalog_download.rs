#[cfg(target_os = "linux")]
use std::fs;

#[cfg(target_os = "linux")]
use crate::support::{catalog_fixture, config_root, temp_dir, with_config_dir, xtop};

#[cfg(target_os = "linux")]
#[test]
fn config_download_installs_theme_from_a_local_catalog() {
    let dir = temp_dir("xtop-download");
    let catalog_path = catalog_fixture(&dir);

    let config_home = dir.join("config");
    let download = with_config_dir(xtop(), &config_home)
        .env("XTOP_CATALOG_URL", &catalog_path)
        .args(["theme", "download", "test-theme"])
        .output()
        .expect("run theme download");
    assert!(
        download.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&download.stderr)
    );
    assert!(config_root(&config_home)
        .join("themes/test-theme.jsonc")
        .is_file());
    assert!(config_root(&config_home).join("assets.json").is_file());

    let set = with_config_dir(xtop(), &config_home)
        .args(["theme", "set", "test-theme"])
        .output()
        .expect("run theme set");
    assert!(
        set.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&set.stderr)
    );
    let config =
        fs::read_to_string(config_root(&config_home).join("config.json")).expect("read config");
    assert!(config.contains("\"theme\": \"test-theme\""));

    let layout_download = with_config_dir(xtop(), &config_home)
        .env("XTOP_CATALOG_URL", &catalog_path)
        .args(["layout", "download", "Test Layout"])
        .output()
        .expect("run layout download");
    assert!(
        layout_download.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&layout_download.stderr)
    );
    assert!(config_root(&config_home)
        .join("layouts/test-layout.jsonc")
        .is_file());

    let layout_set = with_config_dir(xtop(), &config_home)
        .args(["layout", "set", "Test Layout"])
        .output()
        .expect("run layout set");
    assert!(
        layout_set.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&layout_set.stderr)
    );
    let config =
        fs::read_to_string(config_root(&config_home).join("config.json")).expect("read config");
    assert!(config.contains("\"layout_name\": \"Test Layout\""));

    let _ = fs::remove_dir_all(&dir);
}
