use crate::support::with_config_dir;

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::support::xtop;

pub(crate) fn assert_path_and_entrypoint(config_home: &Path, addon: &Path) {
    let path = with_config_dir(xtop(), config_home)
        .args(["addon", "path", "plugin"])
        .output()
        .expect("run addon path plugin");
    assert!(path.status.success());
    let path = String::from_utf8_lossy(&path.stdout);
    assert!(path.contains("plugins:"));
    assert!(path.contains("xtop/plugin"));

    let entrypoint = addon.join("entrypoint.sh");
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
}
