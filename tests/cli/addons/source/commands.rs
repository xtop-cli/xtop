use std::path::Path;

use crate::support::xtop;

pub(crate) fn assert_commands_work(config_home: &Path) {
    let list = xtop()
        .env("XDG_CONFIG_HOME", config_home)
        .args(["addon", "list"])
        .output()
        .expect("run addon list");
    assert!(list.status.success());
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(list.contains("plugins:"));
    assert!(list.contains("fixture"));
    assert!(list.contains("actions: ping"));

    let inspect = xtop()
        .env("XDG_CONFIG_HOME", config_home)
        .args(["addon", "inspect", "fixture"])
        .output()
        .expect("run addon inspect");
    assert!(
        inspect.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&inspect.stderr)
    );
    let inspect = String::from_utf8_lossy(&inspect.stdout);
    assert!(inspect.contains("kind: plugin"));
    assert!(inspect.contains("actions:"));
    assert!(inspect.contains("ping"));

    let actions = xtop()
        .env("XDG_CONFIG_HOME", config_home)
        .args(["addon", "actions", "fixture"])
        .output()
        .expect("run addon actions");
    assert!(actions.status.success());
    assert!(String::from_utf8_lossy(&actions.stdout).contains("Health check"));

    let run = xtop()
        .env("XDG_CONFIG_HOME", config_home)
        .args(["addon", "run", "fixture", "ping"])
        .output()
        .expect("run addon run");
    assert!(
        run.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("pong"));
}
