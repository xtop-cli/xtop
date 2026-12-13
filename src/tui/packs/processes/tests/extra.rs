use super::*;

#[test]
fn ux9_user_column_resolves_login_names_via_uid_to_name() {
    // Kernel mapping present: the login name replaces the numeric uid.
    let state = TinyState::sampled().with_uid(1000, "xscriptor");
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(row.contains("xscriptor"), "login name drawn: {row}");
    assert!(!row.contains("1000"), "uid hidden by the mapping: {row}");

    // No mapping: the numeric uid stays (the honest fallback).
    let state2 = TinyState::sampled();
    let mut term2 = terminal(80, 24);
    draw(&mut term2, &state2, Rect::new(0, 0, 80, 24));
    let row2 = lines(&term2)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(row2.contains("1000"), "numeric uid fallback: {row2}");
}

#[test]
fn ux9_user_column_keeps_unparsable_ids_verbatim() {
    let mut state = TinyState::empty();
    let mut p = process(9, 1.0);
    p.user_id = Some("daemon-ish".into());
    state.set_processes(vec![p]);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-9"))
        .cloned()
        .unwrap_or_default();
    assert!(
        row.contains("daemon"),
        "raw id kept when uid not numeric: {row}"
    );
}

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

#[test]
fn ux9_cpu_spark_column_paints_braille_history_and_placeholder() {
    // History present: braille spark glyphs in the row.
    let state = TinyState::sampled().with_proc_cpu(1, &[5.0, 30.0, 80.0, 20.0, 95.0]);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(
        row.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿')),
        "spark glyphs in the row: {row}"
    );
    // The glyph colors follow the heat ramp: the 95% bucket is alert.
    let buf = term.backend().buffer();
    let mut alert_cells = 0;
    for (y, line) in lines(&term).iter().enumerate() {
        if line.contains("proc-1") {
            for (x, ch) in line.chars().enumerate() {
                if matches!(ch, '⣀' | '⣰' | '⣶' | '⣿') {
                    let cell = buf.cell((x as u16, y as u16)).unwrap();
                    if color_eq(cell.style().fg.unwrap_or_default(), [16, 16, 16]) {
                        alert_cells += 1;
                    }
                }
            }
        }
    }
    assert!(alert_cells > 0, "hot samples paint the alert role");

    // No history for a pid: the dim `·` placeholder stands in.
    let empty = TinyState::sampled();
    let mut term2 = terminal(100, 24);
    draw(&mut term2, &empty, Rect::new(0, 0, 100, 24));
    let row2 = lines(&term2)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(row2.contains('·'), "placeholder on empty history: {row2}");
    assert!(
        !row2.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿')),
        "no fabricated spark: {row2}"
    );
}

#[test]
fn ux9_cpu_spark_respects_block_charset_option() {
    let state = TinyState::sampled()
        .with_options(json!({ "charset": "block" }))
        .with_proc_cpu(1, &[10.0, 50.0, 90.0]);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(
        row.chars()
            .any(|c| matches!(c, '▁' | '▂' | '▃' | '▄' | '▅' | '▆' | '▇' | '█')),
        "block ramp spark under the block charset: {row}"
    );
    assert!(
        !row.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿')),
        "no braille glyphs under the block charset"
    );
}

#[test]
fn ux9_header_lists_all_columns_and_the_spark_caption() {
    let state = TinyState::sampled();
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let header = lines(&term)
        .iter()
        .find(|l| l.contains("PID"))
        .cloned()
        .unwrap_or_default();
    for label in ["PID", "Name", "cpu", "CPU%", "Mem", "User", "Command"] {
        assert!(header.contains(label), "header label {label}: {header}");
    }
}

#[test]
fn processes_tree_renders_parent_child_connectors() {
    let mut state = TinyState::sampled().with_options(json!({ "tree": true }));
    let parent = process(10, 30.0);
    let mut child = process(11, 10.0);
    child.parent_pid = Some(10);
    let mut grandchild = process(12, 5.0);
    grandchild.parent_pid = Some(11);
    state.set_processes(vec![parent, child, grandchild]);

    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("proc-10"), "parent row: {text}");
    assert!(
        text.contains("\u{2514}\u{2500} proc-11"),
        "child connector: {text}"
    );
    assert!(
        text.contains("   \u{2514}\u{2500} proc-"),
        "grandchild indentation: {text}"
    );
}
