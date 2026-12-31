#[cfg(unix)]
use std::fs;

#[cfg(unix)]
use crate::support::{fixture, temp_dir, xtop};

#[cfg(unix)]
#[test]
fn effect_widget_and_extension_install_under_their_own_kind() {
    let dir = temp_dir("xtop-typed-kinds");
    let config_home = dir.join("config");

    for (kind, source, id) in [
        ("effect", fixture("addon-effect"), "effect-fixture"),
        ("widget", fixture("addon-widget"), "widget-fixture"),
        ("extension", fixture("addon-extension"), "ext-fixture"),
    ] {
        let install = xtop()
            .env("XDG_CONFIG_HOME", &config_home)
            .args([kind, "install"])
            .arg(&source)
            .output()
            .expect("run typed install");
        assert!(
            install.status.success(),
            "{kind} stderr: {}",
            String::from_utf8_lossy(&install.stderr)
        );
        assert!(
            config_home
                .join("xtop")
                .join(kind)
                .join(id)
                .join("manifest.json")
                .is_file(),
            "{kind} addon was not installed under its own kind"
        );

        let list = xtop()
            .env("XDG_CONFIG_HOME", &config_home)
            .args([kind, "list"])
            .output()
            .expect("run typed list");
        assert!(list.status.success());
        let list = String::from_utf8_lossy(&list.stdout);
        assert!(list.contains(id), "{kind} list omitted {id}");
    }

    // The generic interface still sees every installed kind.
    let generic = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "list"])
        .output()
        .expect("run addon list");
    assert!(generic.status.success());
    let generic = String::from_utf8_lossy(&generic.stdout);
    for id in ["effect-fixture", "widget-fixture", "ext-fixture"] {
        assert!(generic.contains(id), "addon list omitted {id}");
    }

    let _ = fs::remove_dir_all(&dir);
}
