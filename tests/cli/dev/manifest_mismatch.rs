#[cfg(unix)]
use std::fs;

#[cfg(unix)]
use crate::support::{config_root, fixture, temp_dir, with_config_dir, xtop};

#[cfg(unix)]
#[test]
fn typed_install_rejects_a_mismatched_manifest_before_staging() {
    let dir = temp_dir("xtop-typed-mismatch");
    let config_home = dir.join("config");

    let source = fixture("addon");
    let source_install = with_config_dir(xtop(), &config_home)
        .args(["effect", "install", "--source"])
        .arg(&source)
        .output()
        .expect("run effect install from a plugin source");
    assert!(!source_install.status.success());
    assert!(
        String::from_utf8_lossy(&source_install.stderr).contains("manifest kind 'plugin'"),
        "stderr: {}",
        String::from_utf8_lossy(&source_install.stderr)
    );
    assert!(!config_root(&config_home).join("effect/fixture").exists());

    let widget = fixture("addon-widget");
    let binary_install = with_config_dir(xtop(), &config_home)
        .args(["effect", "install", "--binary"])
        .arg(widget.join("widget.wasm"))
        .arg("--manifest")
        .arg(widget.join("manifest.json"))
        .output()
        .expect("run effect install from a widget binary");
    assert!(!binary_install.status.success());
    assert!(
        String::from_utf8_lossy(&binary_install.stderr).contains("manifest kind 'widget'"),
        "stderr: {}",
        String::from_utf8_lossy(&binary_install.stderr)
    );
    assert!(!config_root(&config_home)
        .join("effect/widget-fixture")
        .exists());

    let _ = fs::remove_dir_all(&dir);
}
