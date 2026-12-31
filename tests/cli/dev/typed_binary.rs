#[cfg(unix)]
use std::fs;

#[cfg(unix)]
use sha2::{Digest, Sha256};

#[cfg(unix)]
use crate::support::{config_root, temp_dir, with_config_dir, xtop};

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

    let install = with_config_dir(xtop(), &config_home)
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
    assert!(config_root(&config_home)
        .join("plugin/typed-binary/bin/tool.sh")
        .is_file());

    let _ = fs::remove_dir_all(&dir);
}
