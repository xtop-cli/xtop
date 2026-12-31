use std::fs;

use crate::support::{config_root, temp_dir, with_config_dir, xtop};

use super::support::make_layer;

#[test]
fn layer_install_list_info_use_remove_round_trip() {
    let root = temp_dir("xtop-layer-lifecycle");
    let config = root.join("config");
    let source = make_layer(&root.join("source"), "demo");

    let list = run(&config, &["layer", "list"]);
    assert!(list.status.success());
    let text = String::from_utf8_lossy(&list.stdout);
    assert!(text.contains("* system"));
    assert!(text.contains("built-in"));

    let install = with_config_dir(xtop(), &config)
        .args(["layer", "install"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );
    assert!(String::from_utf8_lossy(&install.stdout).contains("Installed layer 'demo' 0.1.0"));
    let dir = config_root(&config).join("layers/demo");
    assert!(dir.join("xtop-layer.json").is_file());
    assert!(dir.join("run").is_file());

    let list = run(&config, &["layer", "list"]);
    let text = String::from_utf8_lossy(&list.stdout);
    assert!(text.contains("demo"));
    assert!(text.contains("installed"));

    let info = run(&config, &["layer", "info", "demo"]);
    assert!(info.status.success());
    let text = String::from_utf8_lossy(&info.stdout);
    assert!(text.contains("name: demo"));
    assert!(text.contains("runtime: native"));
    assert!(text.contains("commands: 2"));
    assert!(text.contains("config_fields: 1"));

    let json = run(&config, &["layer", "info", "demo", "--json"]);
    let parsed: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(parsed["name"], "demo");

    let use_layer = run(&config, &["layer", "use", "demo"]);
    assert!(use_layer.status.success());
    let cfg: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(config_root(&config).join("config.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(cfg["layer"], "demo");

    let list = run(&config, &["layer", "list"]);
    assert!(String::from_utf8_lossy(&list.stdout).contains("* demo"));

    let remove = run(&config, &["layer", "remove", "demo"]);
    assert!(remove.status.success());
    assert!(!dir.exists());
    let cfg: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(config_root(&config).join("config.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(cfg["layer"], "system");
    let _ = fs::remove_dir_all(&root);
}

fn run(config: &std::path::Path, args: &[&str]) -> std::process::Output {
    with_config_dir(xtop(), config)
        .args(args)
        .output()
        .expect("run xtop")
}
