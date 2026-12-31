use std::fs;

use crate::support::{config_root, fixture, temp_dir, with_config_dir, xtop};

#[test]
fn plugin_install_list_and_remove_are_kind_scoped() {
    let dir = temp_dir("xtop-typed-plugin");
    let config_home = dir.join("config");
    let source = fixture("addon");

    // A positional path is the shortcut for --source.
    let install = with_config_dir(xtop(), &config_home)
        .args(["plugin", "install"])
        .arg(&source)
        .output()
        .expect("run plugin install");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let addon = config_root(&config_home).join("plugin/fixture");
    assert!(addon.join("manifest.json").is_file());

    let list = with_config_dir(xtop(), &config_home)
        .args(["plugin", "list"])
        .output()
        .expect("run plugin list");
    assert!(list.status.success());
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(list.contains("plugins:"));
    assert!(list.contains("fixture"));
    assert!(list.contains("actions: ping"));

    let effects = with_config_dir(xtop(), &config_home)
        .args(["effect", "list"])
        .output()
        .expect("run effect list");
    assert!(effects.status.success());
    let effects = String::from_utf8_lossy(&effects.stdout);
    assert!(effects.contains("No effect addons installed."));
    assert!(!effects.contains("fixture"));

    // Removing another kind must fail and leave the plugin installed.
    let wrong = with_config_dir(xtop(), &config_home)
        .args(["widget", "remove", "fixture"])
        .output()
        .expect("run widget remove");
    assert!(!wrong.status.success());
    assert!(String::from_utf8_lossy(&wrong.stderr).contains("no widget addon named 'fixture'"));
    assert!(addon.exists());

    let remove = with_config_dir(xtop(), &config_home)
        .args(["plugin", "remove", "fixture"])
        .output()
        .expect("run plugin remove");
    assert!(
        remove.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&remove.stderr)
    );
    assert!(String::from_utf8_lossy(&remove.stdout).contains("Removed plugin addon 'fixture'"));
    assert!(!addon.exists());

    let _ = fs::remove_dir_all(&dir);
}
