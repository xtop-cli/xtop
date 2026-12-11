//! Runtime addon install, list, path and remove tests.

#![cfg(target_os = "linux")]

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use sha2::{Digest, Sha256};

use crate::support::{temp_dir, xtop};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/addon")
}

/// A tiny external WASM host fixture for tests that execute widget addons.
fn wasm_host_fixture(dir: &Path) -> PathBuf {
    fs::create_dir_all(dir).expect("create test dir");
    let host = dir.join("xtop-wasm-host");
    fs::write(
        &host,
        r#"#!/bin/sh
while IFS= read -r line; do
  case "$line" in
    *'"type":"manifest"'*) printf '%s\n' '{"type":"manifest","manifest":{"name":"widget-fixture","version":"0.1.0","max_processes":7}}' ;;
    *'"type":"shutdown"'*) exit 0 ;;
    *) printf '%s\n' '{"type":"draw","ops":[]}' ;;
  esac
done
"#,
    )
    .expect("write wasm host fixture");
    fs::set_permissions(&host, fs::Permissions::from_mode(0o755))
        .expect("make wasm host fixture executable");
    host
}

#[test]
fn source_addon_installs_lists_and_removes() {
    let dir = temp_dir("xtop-addon-source");
    let config_home = dir.join("config");
    let source = fixture();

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

    let addon = config_home.join("xtop/plugin/fixture");
    assert!(addon.join("manifest.json").is_file());
    let entrypoint = addon.join("entrypoint.sh");
    assert!(entrypoint.is_file());
    let mode = fs::metadata(&entrypoint)
        .expect("read entrypoint metadata")
        .permissions()
        .mode();
    assert_ne!(mode & 0o111, 0, "entrypoint must be executable");

    let repeat = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "install", "--source"])
        .arg(&source)
        .output()
        .expect("repeat addon install");
    assert!(!repeat.status.success());
    let forced = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "install", "--source"])
        .arg(&source)
        .arg("--force")
        .output()
        .expect("force addon install");
    assert!(
        forced.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&forced.stderr)
    );

    let list = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "list"])
        .output()
        .expect("run addon list");
    assert!(list.status.success());
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(list.contains("plugins:"));
    assert!(list.contains("fixture"));
    assert!(list.contains("actions: ping"));

    let inspect = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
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
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "actions", "fixture"])
        .output()
        .expect("run addon actions");
    assert!(actions.status.success());
    assert!(String::from_utf8_lossy(&actions.stdout).contains("Health check"));

    let run = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "run", "fixture", "ping"])
        .output()
        .expect("run addon run");
    assert!(
        run.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("pong"));

    let path = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "path", "plugin"])
        .output()
        .expect("run addon path plugin");
    assert!(path.status.success());
    let path = String::from_utf8_lossy(&path.stdout);
    assert!(path.contains("plugins:"));
    assert!(path.contains("xtop/plugin"));

    let mut child = Command::new(&entrypoint)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("run installed entrypoint");
    child
        .stdin
        .as_mut()
        .expect("entrypoint stdin")
        .write_all(b"{\"id\":1,\"method\":\"execute\",\"params\":{}}\n")
        .expect("write request");
    let output = child.wait_with_output().expect("read entrypoint output");
    assert!(String::from_utf8_lossy(&output.stdout).contains("\"pong\""));

    let remove = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "remove", "fixture"])
        .output()
        .expect("run addon remove");
    assert!(
        remove.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&remove.stderr)
    );
    assert!(String::from_utf8_lossy(&remove.stdout).contains("Removed plugin addon 'fixture'"));
    assert!(!addon.exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn widget_wasm_addon_installs_and_copies_the_module_without_exec_bits() {
    let dir = temp_dir("xtop-addon-widget");
    let config_home = dir.join("config");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/addon-widget");
    let host = wasm_host_fixture(&dir);

    let install = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "install", "--source"])
        .arg(&source)
        .output()
        .expect("run widget addon install");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let addon = config_home.join("xtop/widget/widget-fixture");
    assert!(addon.join("manifest.json").is_file());
    let module = addon.join("widget.wasm");
    assert!(module.is_file());
    let bytes = fs::read(&module).expect("read module");
    assert!(bytes.starts_with(b"\0asm"), "fixture must be a wasm module");
    assert!(bytes.len() > 8, "fixture must be a complete module");
    let mode = fs::metadata(&module)
        .expect("read module metadata")
        .permissions()
        .mode();
    assert_eq!(mode & 0o111, 0, "wasm modules are data, not executables");

    let list = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "list"])
        .output()
        .expect("run addon list");
    assert!(list.status.success());
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(list.contains("widgets:"));
    assert!(list.contains("widget-fixture"));

    let status = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .env("XTOP_WASM_HOST", &host)
        .args(["addon", "execute", "widget-fixture", "status"])
        .output()
        .expect("run the installed widget addon");
    assert!(
        status.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    let status: serde_json::Value = serde_json::from_slice(&status.stdout).expect("status is JSON");
    assert_eq!(status["name"], "widget-fixture");

    let remove = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "remove", "widget-fixture"])
        .output()
        .expect("run widget addon remove");
    assert!(remove.status.success());
    assert!(!addon.exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn widget_wasm_source_builds_the_wasm_target_and_prefers_the_entrypoint_stem() {
    let dir = temp_dir("xtop-addon-widget-build");
    let config_home = dir.join("config");
    let source = dir.join("source");
    let bin = dir.join("bin");
    fs::create_dir_all(&source).expect("create source");
    fs::create_dir_all(&bin).expect("create fake bin");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/addon-widget/widget.wasm");

    fs::write(
        source.join("manifest.json"),
        r#"{
  "schema": 1,
  "id": "source-widget",
  "name": "Source Widget",
  "version": "0.1.0",
  "kind": "widget",
  "protocol": "wasm_v1",
  "entrypoint": "demo.wasm"
}"#,
    )
    .expect("write manifest");
    fs::write(
        source.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("write cargo manifest");

    let cargo = bin.join("cargo");
    fs::write(
        &cargo,
        r#"#!/bin/sh
set -eu
printf '%s\n' "$*" > cargo-args.txt
mkdir -p target/wasm32-unknown-unknown/release
printf 'other' > target/wasm32-unknown-unknown/release/other.wasm
cp "$XTOP_TEST_WASM" target/wasm32-unknown-unknown/release/demo.wasm
"#,
    )
    .expect("write fake cargo");
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755))
        .expect("make fake cargo executable");

    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let install = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .env("PATH", path)
        .env("XTOP_TEST_WASM", &fixture)
        .args(["addon", "install", "--source"])
        .arg(&source)
        .output()
        .expect("run widget source build install");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let args = fs::read_to_string(source.join("cargo-args.txt")).expect("read cargo args");
    assert!(args.contains("--target wasm32-unknown-unknown"));
    let installed = config_home.join("xtop/widget/source-widget/demo.wasm");
    assert_eq!(
        fs::read(&installed).expect("read installed module"),
        fs::read(&fixture).expect("read fixture module")
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn binary_wasm_widget_installs_without_exec_bits() {
    let dir = temp_dir("xtop-addon-widget-binary");
    let config_home = dir.join("config");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/addon-widget");

    let install = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
        .args(["addon", "install", "--binary"])
        .arg(fixture.join("widget.wasm"))
        .arg("--manifest")
        .arg(fixture.join("manifest.json"))
        .output()
        .expect("run binary widget addon install");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let module = config_home.join("xtop/widget/widget-fixture/widget.wasm");
    assert!(module.is_file());
    let mode = fs::metadata(&module)
        .expect("read module metadata")
        .permissions()
        .mode();
    assert_eq!(mode & 0o111, 0, "wasm modules are data, not executables");

    let _ = fs::remove_dir_all(&dir);
}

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

    let install = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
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
    let entrypoint = config_home.join("xtop/plugin/binary-fixture/bin/tool.sh");
    assert!(entrypoint.is_file());
    let mode = fs::metadata(&entrypoint)
        .expect("read binary entrypoint metadata")
        .permissions()
        .mode();
    assert_ne!(mode & 0o111, 0, "binary entrypoint must be executable");

    let bad = xtop()
        .env("XDG_CONFIG_HOME", &config_home)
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

#[test]
fn effect_addon_installs_lists_and_answers_frame() {
    let dir = temp_dir("xtop-addon-effect");
    let config_home = dir.join("config");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/addon-effect");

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

fn fixture_extension() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/addon-extension")
}

#[test]
fn extension_addon_installs_and_executes_actions() {
    let dir = temp_dir("xtop-addon-extension");
    let config_home = dir.join("config");
    let source = fixture_extension();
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
