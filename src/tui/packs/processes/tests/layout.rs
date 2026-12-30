use super::support::*;

#[test]
fn processes_sort_marker_sits_only_in_the_sorted_header_cell() {
    let state = TinyState::sampled()
        .with_options(json!({}))
        .with_sort_desc(true);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let body = body_lines(&term);
    let header = body
        .iter()
        .find(|l| l.contains("PID"))
        .cloned()
        .unwrap_or_default();
    assert!(header.contains("CPU% ▼"), "sorted header cell: {header}");
    assert!(header.contains("▼") && !header.contains("▲"));
    for row in &body {
        if row.contains("proc-") {
            assert!(!row.contains('▼'), "no marker in data rows: {row}");
        }
    }
    // Ascending flips the marker.
    let asc = TinyState::sampled()
        .with_options(json!({}))
        .with_sort_desc(false);
    let mut term2 = terminal(80, 24);
    draw(&mut term2, &asc, Rect::new(0, 0, 80, 24));
    let header2 = body_lines(&term2)
        .iter()
        .find(|l| l.contains("PID"))
        .cloned()
        .unwrap_or_default();
    assert!(header2.contains("▲"), "ascending marker: {header2}");
}

#[test]
fn processes_title_carries_direction_always() {
    let state = TinyState::sampled().with_sort_desc(false);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    assert!(all_text(&term).contains("(sort: CPU% ▲)"));
}

#[test]
fn processes_columns_are_aligned_across_rows() {
    let mut state = TinyState::empty();
    let mut procs = Vec::new();
    for pid in [871_363u32, 80_128, 2_695_590, 943] {
        let mut p = process(pid, pid as f64 / 100_000.0);
        p.name = format!("name-{pid}");
        procs.push(p);
    }
    state.set_processes(procs);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let body = body_lines(&term);
    let data_rows: Vec<&String> = body.iter().filter(|l| l.contains("name-")).collect();
    assert!(data_rows.len() >= 3, "rows rendered: {data_rows:?}");
    // Separator glyphs of every data row align with the header's.
    let header = body.iter().find(|l| l.contains("PID")).unwrap();
    let seps: Vec<usize> = header
        .chars()
        .enumerate()
        .filter(|&(_, c)| c == '│')
        .map(|(i, _)| i)
        .collect();
    assert!(seps.len() >= 3, "dim separators present: {header}");
    for row in &data_rows {
        let row_seps: Vec<usize> = row
            .chars()
            .enumerate()
            .filter(|&(_, c)| c == '│')
            .map(|(i, _)| i)
            .collect();
        assert_eq!(
            row_seps, seps,
            "row `{row}` keeps the column separators aligned"
        );
    }
}

#[test]
fn processes_name_truncation_appends_ellipsis() {
    let mut state = TinyState::empty();
    let mut long = process(7, 1.0);
    long.name = "x".repeat(90);
    state.set_processes(vec![long]);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains('…'), "long name truncated with ellipsis");
}
