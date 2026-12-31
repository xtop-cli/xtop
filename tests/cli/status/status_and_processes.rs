use crate::support::xtop;

#[test]
fn status_and_processes_produce_json_and_human_output() {
    let status = xtop()
        .args(["status", "--json"])
        .output()
        .expect("run status");
    assert!(status.status.success());
    let value: serde_json::Value = serde_json::from_slice(&status.stdout).expect("status JSON");
    assert_eq!(value["schema"], 1);
    assert_eq!(value["kind"], "status");
    assert!(value["host"].is_object());
    assert!(value["cpu"].is_object());
    assert!(value["memory"].is_object());

    let processes = xtop()
        .args([
            "processes",
            "--json",
            "--limit",
            "3",
            "--sort",
            "pid",
            "--asc",
        ])
        .output()
        .expect("run processes");
    assert!(processes.status.success());
    let value: serde_json::Value =
        serde_json::from_slice(&processes.stdout).expect("processes JSON");
    assert_eq!(value["kind"], "processes");
    let list = value["processes"].as_array().expect("process array");
    assert!(list.len() <= 3);
    if let Some(process) = list.first() {
        assert!(process.get("environ").is_none());
        assert!(process.get("pid").is_some());
    }

    let human = xtop()
        .args(["processes", "--limit", "1"])
        .output()
        .expect("run human processes");
    assert!(human.status.success());
    assert!(String::from_utf8_lossy(&human.stdout).contains("PID"));
}
