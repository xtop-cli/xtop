use std::fs;
use std::os::unix::fs::PermissionsExt;

use sha2::{Digest, Sha256};

use crate::support::{config_root, temp_dir, with_config_dir, xtop};

#[test]
fn binary_addon_checks_sha256_and_installs_under_the_manifest_kind() {
    let dir = temp_dir("xtop-addon-binary");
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
  "id": "binary-fixture",
  "name": "Binary Fixture",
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

    let install = with_config_dir(xtop(), &config_home)
        .args(["addon", "install", "--binary"])
        .arg(&binary)
        .args(["--sha256", &sha, "--manifest"])
        .arg(&manifest)
        .output()
        .expect("run addon install --binary");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );
    let entrypoint = config_root(&config_home).join("plugin/binary-fixture/bin/tool.sh");
    assert!(entrypoint.is_file());
    let mode = fs::metadata(&entrypoint)
        .expect("read binary entrypoint metadata")
        .permissions()
        .mode();
    assert_ne!(mode & 0o111, 0, "binary entrypoint must be executable");

    let bad = with_config_dir(xtop(), &config_home)
        .args(["addon", "install", "--binary"])
        .arg(&binary)
        .args(["--sha256", &"0".repeat(64), "--manifest"])
        .arg(&manifest)
        .arg("--force")
        .output()
        .expect("run addon install --binary with a bad checksum");
    assert!(!bad.status.success());

    let _ = fs::remove_dir_all(&dir);
}
