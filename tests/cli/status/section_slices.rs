use crate::support::xtop;

#[test]
fn status_sections_return_only_their_slice() {
    let memory = xtop()
        .args(["status", "memory", "--json"])
        .output()
        .expect("run status memory");
    assert!(memory.status.success());
    let value: serde_json::Value = serde_json::from_slice(&memory.stdout).expect("memory JSON");
    assert_eq!(value["schema"], 1);
    assert_eq!(value["kind"], "status");
    assert!(value["memory"].is_object());
    assert!(value.get("cpu").is_none());
    assert!(value.get("disks").is_none());
    assert!(value.get("processes").is_none());

    let cpu = xtop()
        .args(["status", "cpu", "--json"])
        .output()
        .expect("run status cpu");
    assert!(cpu.status.success());
    let value: serde_json::Value = serde_json::from_slice(&cpu.stdout).expect("cpu JSON");
    assert!(value["cpu"].is_object());
    assert!(value.get("memory").is_none());

    let human = xtop()
        .args(["status", "memory"])
        .output()
        .expect("run status memory human");
    assert!(human.status.success());
    let human = String::from_utf8_lossy(&human.stdout);
    assert!(human.starts_with("memory: "));
    assert!(!human.contains("cpu: "));
}
