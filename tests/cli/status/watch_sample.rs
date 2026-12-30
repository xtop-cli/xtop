use crate::support::xtop;

#[test]
fn watch_can_emit_one_json_sample() {
    let out = xtop()
        .args(["watch", "--count", "1", "--jsonl"])
        .output()
        .expect("run watch");
    assert!(out.status.success());
    let line = String::from_utf8_lossy(&out.stdout);
    let value: serde_json::Value = serde_json::from_str(line.trim()).expect("watch JSONL");
    assert_eq!(value["kind"], "status");
}
