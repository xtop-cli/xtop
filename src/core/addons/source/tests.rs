use super::wasm::wasm_artifact;
use std::fs;
use std::path::PathBuf;

fn temp_root(label: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("xtop-wasm-artifact-{}-{label}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    root
}

#[test]
fn wasm_artifact_prefers_the_entrypoint_stem() {
    let root = temp_root("stem");
    let release = root.join("target/wasm32-unknown-unknown/release");
    fs::create_dir_all(&release).unwrap();
    fs::write(release.join("other.wasm"), b"other").unwrap();
    fs::write(release.join("clock.wasm"), b"clock").unwrap();

    let found = wasm_artifact(&root, "clock.wasm").unwrap();
    assert_eq!(found.file_name().unwrap(), "clock.wasm");
    let fallback = wasm_artifact(&root, "missing.wasm").unwrap();
    assert_eq!(fallback.file_name().unwrap(), "clock.wasm");

    let _ = fs::remove_dir_all(root);
}

#[test]
fn wasm_artifact_requires_a_built_module() {
    let root = temp_root("empty");
    fs::create_dir_all(root.join("target/wasm32-unknown-unknown/release")).unwrap();
    let error = wasm_artifact(&root, "widget.wasm").unwrap_err().to_string();
    assert!(error.contains("no .wasm artifact"));
    let _ = fs::remove_dir_all(root);
}
