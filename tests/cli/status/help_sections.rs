use crate::support::help;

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
