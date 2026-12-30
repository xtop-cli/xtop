use std::fs;

use crate::support::{fixture, temp_dir};

use super::source;

#[test]
fn source_addon_installs_lists_and_removes() {
    let dir = temp_dir("xtop-addon-source");
    let config_home = dir.join("config");
    let source_dir = fixture("addon");
    let addon = source::install_and_force_reinstall(&config_home, &source_dir);
    source::assert_commands_work(&config_home);
    source::assert_path_and_entrypoint(&config_home, &addon);
    source::remove_and_assert_absent(&config_home, &addon);
    let _ = fs::remove_dir_all(&dir);
}
