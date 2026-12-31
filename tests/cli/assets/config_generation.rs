#[cfg(target_os = "linux")]
use std::fs;

#[cfg(target_os = "linux")]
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
