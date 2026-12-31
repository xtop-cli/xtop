#[cfg(target_os = "linux")]
use std::fs;

#[cfg(target_os = "linux")]
use crate::support::{config_root, temp_dir, with_config_dir, xtop};

#[cfg(target_os = "linux")]
#[test]
fn gen_config_creates_base_assets() {
    let dir = temp_dir("xtop-gen-config");
    let out = with_config_dir(xtop(), &dir)
        .arg("--gen-config")
        .output()
        .expect("run --gen-config");
    assert!(out.status.success());
    assert!(config_root(&dir).join("config.json").is_file());
    assert!(config_root(&dir).join("themes/x.jsonc").is_file());
    assert!(config_root(&dir).join("layouts/base.jsonc").is_file());
    let _ = fs::remove_dir_all(&dir);
}
