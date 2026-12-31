use crate::support::{config_root, with_config_dir};

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::support::xtop;

pub(crate) fn install_and_force_reinstall(config_home: &Path, source: &Path) -> PathBuf {
    let install = with_config_dir(xtop(), config_home)
        .args(["addon", "install", "--source"])
        .arg(source)
        .output()
        .expect("run addon install --source");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let addon = config_root(config_home).join("plugin/fixture");
    assert!(addon.join("manifest.json").is_file());
    let entrypoint = addon.join("entrypoint.sh");
    assert!(entrypoint.is_file());
    let mode = fs::metadata(&entrypoint)
        .expect("read entrypoint metadata")
        .permissions()
        .mode();
    assert_ne!(mode & 0o111, 0, "entrypoint must be executable");

    let repeat = with_config_dir(xtop(), config_home)
        .args(["addon", "install", "--source"])
        .arg(source)
        .output()
        .expect("repeat addon install");
    assert!(!repeat.status.success());
    let forced = with_config_dir(xtop(), config_home)
        .args(["addon", "install", "--source"])
        .arg(source)
        .arg("--force")
        .output()
        .expect("force addon install");
    assert!(
        forced.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&forced.stderr)
    );
    addon
}
