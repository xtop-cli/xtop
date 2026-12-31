use std::fs;

use sha2::{Digest, Sha256};

use crate::support::{config_root, temp_dir, with_config_dir, xtop};

use super::super::support::make_layer;

#[test]
fn binary_install_verifies_sha256() {
    let root = temp_dir("xtop-layer-binary");
    let config = root.join("config");
    let source = make_layer(&root.join("source"), "demo");
    let binary = source.join("run");
    let manifest = source.join("xtop-layer.json");
    let bytes = fs::read(&binary).unwrap();
    let sha = format!("{:x}", Sha256::digest(&bytes));

    let bad = with_config_dir(xtop(), &config)
        .args([
            "layer",
            "install",
            "demo",
            "--binary",
            binary.to_str().unwrap(),
            "--manifest",
            manifest.to_str().unwrap(),
            "--sha256",
            "00",
        ])
        .output()
        .unwrap();
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("sha256 mismatch"));

    let ok = with_config_dir(xtop(), &config)
        .args([
            "layer",
            "install",
            "demo",
            "--binary",
            binary.to_str().unwrap(),
            "--manifest",
            manifest.to_str().unwrap(),
            "--sha256",
            &sha,
        ])
        .output()
        .unwrap();
    assert!(
        ok.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
    assert!(config_root(&config).join("layers/demo/run").is_file());
    let _ = fs::remove_dir_all(&root);
}
