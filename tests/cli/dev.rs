//! Typed runtime-addon command tests (plugin, effect, widget, extension)
//! plus layout validation.

use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::support::{temp_dir, xtop};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[test]
fn plugin_install_list_and_remove_are_kind_scoped() {
    let dir = temp_dir("xtop-typed-plugin");
    let config_home = dir.join("config");
    let source = fixture("addon");

    // A positional path is the shortcut for --source.
    let install = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["plugin", "install"])
        .arg(&source)
        .output()
        .expect("run plugin install");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let addon = config_home.join("xtop/plugin/fixture");
    assert!(addon.join("manifest.json").is_file());

    let list = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["plugin", "list"])
        .output()
        .expect("run plugin list");
    assert!(list.status.success());
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(list.contains("plugins:"));
    assert!(list.contains("fixture"));
    assert!(list.contains("actions: ping"));

    let effects = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["effect", "list"])
        .output()
        .expect("run effect list");
    assert!(effects.status.success());
    let effects = String::from_utf8_lossy(&effects.stdout);
    assert!(effects.contains("No effect addons installed."));
    assert!(!effects.contains("fixture"));

    // Removing another kind must fail and leave the plugin installed.
    let wrong = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["widget", "remove", "fixture"])
        .output()
        .expect("run widget remove");
    assert!(!wrong.status.success());
    assert!(String::from_utf8_lossy(&wrong.stderr).contains("no widget addon named 'fixture'"));
    assert!(addon.exists());

    let remove = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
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

#[cfg(unix)]
#[test]
fn typed_install_rejects_a_mismatched_manifest_before_staging() {
    let dir = temp_dir("xtop-typed-mismatch");
    let config_home = dir.join("config");

    let source = fixture("addon");
    let source_install = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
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
    assert!(!config_home.join("xtop/effect/fixture").exists());

    let widget = fixture("addon-widget");
    let binary_install = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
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
    assert!(!config_home.join("xtop/effect/widget-fixture").exists());

    let _ = fs::remove_dir_all(&dir);
}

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

#[cfg(unix)]
#[test]
fn typed_binary_install_checks_the_checksum_and_manifest_kind() {
    let dir = temp_dir("xtop-typed-binary");
    fs::create_dir_all(&dir).expect("create test dir");
    let config_home = dir.join("config");
    let binary = dir.join("tool.sh");
    fs::write(
        &binary,
        "#!/bin/sh\nwhile IFS= read -r line; do printf '{\"id\":1,\"result\":null}\\n'; done\n",
    )
    .expect("write binary fixture");
    let manifest = dir.join("manifest.json");
    fs::write(
        &manifest,
        r#"{
  "schema": 1,
  "id": "typed-binary",
  "name": "Typed Binary",
  "version": "0.1.0",
  "kind": "plugin",
  "protocol": "process_json_v1",
  "entrypoint": "bin/tool.sh"
}"#,
    )
    .expect("write binary manifest");
    let sha = format!(
        "{:x}",
        Sha256::digest(fs::read(&binary).expect("read binary"))
    );

    let install = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["plugin", "install", "--binary"])
        .arg(&binary)
        .args(["--sha256", &sha, "--manifest"])
        .arg(&manifest)
        .output()
        .expect("run typed binary install");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );
    assert!(config_home
        .join("xtop/plugin/typed-binary/bin/tool.sh")
        .is_file());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn layout_check_validates_structure_and_exit_codes() {
    let dir = temp_dir("xtop-dev-layout-test");
    fs::create_dir_all(&dir).expect("create temp dir");
    let valid = dir.join("valid.jsonc");
    let invalid = dir.join("invalid.jsonc");
    fs::write(
        &valid,
        r#"{
            // a widget leaf is a valid root
            "name": "CLI Test",
            "root": { "widget": "cpu", "size": "*" }
        }"#,
    )
    .expect("write valid layout");
    fs::write(&invalid, "{ invalid }").expect("write invalid layout");

    let ok = xtop()
        .args(["layout", "check", valid.to_str().unwrap()])
        .output()
        .expect("run valid layout check");
    assert!(ok.status.success());
    assert!(String::from_utf8_lossy(&ok.stdout).contains("is valid"));

    let bad = xtop()
        .args(["layout", "check", invalid.to_str().unwrap()])
        .output()
        .expect("run layout check");
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("INVALID"));

    let _ = fs::remove_dir_all(&dir);
}
