use crate::support::{fixture, temp_dir, xtop};

#[test]
fn extension_addon_installs_and_executes_actions() {
    let dir = temp_dir("xtop-addon-extension");
    let config_home = dir.join("config");
    let source = fixture("addon-extension");
    let install = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "install", "--source"])
        .arg(&source)
        .output()
        .expect("run addon install --source");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );
    let list = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "list"])
        .output()
        .expect("run addon list");
    assert!(list.status.success());
    assert!(String::from_utf8_lossy(&list.stdout).contains("ext-fixture"));
    let run = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "execute", "ext-fixture", "ping"])
        .output()
        .expect("run addon execute");
    assert!(
        run.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout).trim(), "ext-ok");
}
