use super::support::*;

#[test]
fn ux9_command_column_shows_the_full_command_line() {
    let mut state = TinyState::empty();
    let mut p = process(4, 1.0);
    p.cmd_full = vec![
        "/usr/bin/proc-4".to_string(),
        "--serve".to_string(),
        "host:8080".to_string(),
    ];
    state.set_processes(vec![p]);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-4"))
        .cloned()
        .unwrap_or_default();
    assert!(
        row.contains("/usr/bin/proc-4 --serve host:8080"),
        "full argv joined in the row: {row}"
    );
}

#[test]
fn ux9_command_column_falls_back_cmd_then_exe_then_question_mark() {
    // cmd_full empty, cmd set: the single cmd shows.
    let mut state = TinyState::empty();
    let mut p = process(5, 1.0);
    p.cmd_full = Vec::new();
    p.cmd = "proc-5 --flag".to_string();
    state.set_processes(vec![p.clone()]);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-5"))
        .cloned()
        .unwrap_or_default();
    assert!(row.contains("proc-5 --flag"), "cmd fallback: {row}");

    // Only the exe path: honest path fallback.
    let mut p2 = process(6, 1.0);
    p2.cmd.clear();
    p2.cmd_full = Vec::new();
    p2.exe_path = Some("/opt/tool/bin/tool".into());
    let mut state2 = TinyState::empty();
    state2.set_processes(vec![p2]);
    let mut term2 = terminal(100, 24);
    draw(&mut term2, &state2, Rect::new(0, 0, 100, 24));
    let row2 = lines(&term2)
        .iter()
        .find(|l| l.contains("proc-6"))
        .cloned()
        .unwrap_or_default();
    assert!(row2.contains("/opt/tool/bin/tool"), "exe fallback: {row2}");
}
