use std::fs;

use crate::support::{config_root, temp_dir, with_config_dir, xtop};

use super::super::support::make_layer;

#[test]
fn catalog_install_uses_route_index_and_entry_source() {
    let root = temp_dir("xtop-layer-catalog");
    let config = root.join("config");
    let source = make_layer(&root.join("repo"), "demo");
    let index = root.join("index.json");
    fs::write(
        &index,
        format!(
            r#"{{
  "schema_version": 1,
  "catalog_version": "0.1.0",
  "entries": [
    {{ "name": "demo", "version": "0.1.0", "kind": "layer", "runtime": "native", "source": "{}" }}
  ]
}}"#,
            source.display()
        ),
    )
    .unwrap();
    let catalog = root.join("catalog.json");
    fs::write(
        &catalog,
        format!(
            r#"{{
  "schema_version": 1,
  "catalog_version": "0.1.0",
  "routes": [
    {{ "category": "demo", "priority": 0, "repo": "unused", "index": "{}" }}
  ]
}}"#,
            index.display()
        ),
    )
    .unwrap();
    let install = with_config_dir(xtop(), &config)
        .env("XTOP_LAYERS_CATALOG_URL", &catalog)
        .args(["layer", "install", "demo"])
        .output()
        .unwrap();
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );
    assert!(config_root(&config).join("layers/demo/run").is_file());

    let missing = with_config_dir(xtop(), &config)
        .env("XTOP_LAYERS_CATALOG_URL", &catalog)
        .args(["layer", "install", "nope"])
        .output()
        .unwrap();
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("not found in the catalog"));
    let _ = fs::remove_dir_all(&root);
}
