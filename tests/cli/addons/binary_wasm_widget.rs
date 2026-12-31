use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::support::{config_root, fixture, temp_dir, with_config_dir, xtop};

#[test]
fn binary_wasm_widget_installs_without_exec_bits() {
    let dir = temp_dir("xtop-addon-widget-binary");
    let config_home = dir.join("config");
    let source = fixture("addon-widget");

    let install = with_config_dir(xtop(), &config_home)
        .args(["addon", "install", "--binary"])
        .arg(source.join("widget.wasm"))
        .arg("--manifest")
        .arg(source.join("manifest.json"))
        .output()
        .expect("run binary widget addon install");
    assert!(
        install.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let module = config_root(&config_home).join("widget/widget-fixture/widget.wasm");
    assert!(module.is_file());
    let mode = fs::metadata(&module)
        .expect("read module metadata")
        .permissions()
        .mode();
    assert_eq!(mode & 0o111, 0, "wasm modules are data, not executables");

    let _ = fs::remove_dir_all(&dir);
}
