use std::fs;
use std::path::PathBuf;

use serde_json::json;

use crate::core::addons::host::ProcessHost;

use super::support::script;

#[test]
fn process_host_exchanges_json_lines() {
    let (dir, path) = script();
    let mut host = ProcessHost::new(path);
    let result = host
        .request("execute", json!({"action": "ping", "params": ""}))
        .expect("execute request");
    assert_eq!(result["line"], "ok");
    let tick = host
        .request("tick", json!({"tick": 1}))
        .expect("tick request");
    assert_eq!(tick["line"], "ok");
    drop(host);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn process_host_reports_a_missing_entrypoint() {
    let mut host = ProcessHost::new(PathBuf::from("/nonexistent/xtop-addon"));
    assert!(host.request("tick", json!(null)).is_err());
}
