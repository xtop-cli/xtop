use crate::support::with_config_dir;

use std::path::Path;

use crate::support::xtop;

pub(crate) fn remove_and_assert_absent(config_home: &Path, addon: &Path) {
    let remove = with_config_dir(xtop(), config_home)
        .args(["addon", "remove", "fixture"])
        .output()
        .expect("run addon remove");
    assert!(
        remove.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&remove.stderr)
    );
    assert!(String::from_utf8_lossy(&remove.stdout).contains("Removed plugin addon 'fixture'"));
    assert!(!addon.exists());
}
