//! Status, process, watch and terminal behavior tests.

use crate::support::{help, xtop};

#[test]
fn status_help_lists_sections_without_global_commands() {
    let status = help(&["status", "--help"]);
    assert!(status.status.success());
    let status = String::from_utf8_lossy(&status.stdout);
    assert!(status.starts_with("xtop status - "));
    assert!(status.contains("xtop status [section] [--json]"));
    assert!(status.contains("memory"));
    assert!(status.contains("disk-io"));
    assert!(!status.contains("theme list"));
    assert!(!status.contains("config download"));

    let memory = help(&["status", "memory", "--help"]);
    assert!(memory.status.success());
    let memory = String::from_utf8_lossy(&memory.stdout);
    assert!(memory.starts_with("xtop status memory - "));
    assert!(memory.contains("Usage:\n  xtop status memory [--json]"));
    assert!(memory.contains("JSON key: memory."));
}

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

#[test]
fn tui_requires_a_terminal_without_emitting_screen_sequences() {
    let out = xtop().output().expect("run xtop without a terminal");
    assert!(!out.status.success());
    assert!(
        out.stdout.is_empty(),
        "non-TTY startup must not emit alternate-screen/mouse sequences"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("requires a terminal"),
        "status={:?} stdout={:?} stderr={:?}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        stderr
    );
}
