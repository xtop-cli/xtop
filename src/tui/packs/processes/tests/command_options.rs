use super::support::*;

#[test]
fn ux9_command_column_truncates_and_can_be_hidden() {
    let mut state = TinyState::empty();
    let mut p = process(4, 1.0);
    p.cmd_full = vec!["x".repeat(120)];
    state.set_processes(vec![p]);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-4"))
        .cloned()
        .unwrap_or_default();
    assert!(row.contains('…'), "long command truncated: {row}");
    assert!(
        row.chars().count() <= 80,
        "row stays inside the frame: {row}"
    );

    // The `columns.cmd` toggle removes the column entirely.
    let hidden = TinyState::empty().with_options(json!({ "columns": { "cmd": false } }));
    let mut term2 = terminal(80, 24);
    let mut st = hidden;
    let mut q = process(4, 1.0);
    q.cmd_full = vec!["x".repeat(120)];
    st.set_processes(vec![q]);
    draw(&mut term2, &st, Rect::new(0, 0, 80, 24));
    let header = lines(&term2)
        .iter()
        .find(|l| l.contains("PID"))
        .cloned()
        .unwrap_or_default();
    assert!(
        !header.contains("Command"),
        "command column hidden by option: {header}"
    );
}
