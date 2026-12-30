use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

use crate::support::{fixture, temp_dir, xtop};

#[test]
fn effect_addon_installs_lists_and_answers_frame() {
    let dir = temp_dir("xtop-addon-effect");
    let config_home = dir.join("config");
    let source = fixture("addon-effect");

    let install = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "install", "--source"])
        .arg(&source)
        .output()
        .expect("run effect addon install");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let addon = config_home.join("xtop/effect/effect-fixture");
    let entrypoint = addon.join("entrypoint.sh");
    assert!(addon.join("manifest.json").is_file());
    assert!(entrypoint.is_file());

    let list = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "list"])
        .output()
        .expect("run addon list");
    assert!(list.status.success());
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(list.contains("effects:"));
    assert!(list.contains("effect-fixture"));

    let path = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "path", "effect"])
        .output()
        .expect("run addon path effect");
    assert!(path.status.success());
    let path = String::from_utf8_lossy(&path.stdout);
    assert!(path.contains("effects:"));
    assert!(path.contains("xtop/effect"));

    let mut child = Command::new(&entrypoint)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("run installed effect entrypoint");
    child
        .stdin
        .as_mut()
        .expect("effect entrypoint stdin")
        .write_all(b"{\"id\":7,\"method\":\"frame\",\"params\":{}}\n")
        .expect("write frame request");
    let output = child.wait_with_output().expect("read effect output");
    let output = String::from_utf8_lossy(&output.stdout);
    assert!(output.contains("\"symbol\":\"*\""));
    assert!(output.contains("\"rgb\":[255,0,0]"));

    let remove = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "remove", "effect-fixture"])
        .output()
        .expect("run effect addon remove");
    assert!(remove.status.success());
    assert!(!addon.exists());

    let _ = fs::remove_dir_all(&dir);
}
