use crate::core::plugin_contract::model::ProcessInfo;
use crate::core::render::WidgetState;
use crate::tui::packs::processes::options::{format_total_cpu, window_start};
use crate::tui::packs::processes::render;
use crate::tui::packs::testkit::*;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::Terminal;
use serde_json::json;
fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`processes` failed to render: {e}"));
}

#[test]
fn format_total_cpu_boundary_rules() {
    assert_eq!(format_total_cpu(0.7), "0.7");
    assert_eq!(format_total_cpu(9.99), "10.0");
    assert_eq!(format_total_cpu(9.4), "9.4");
    assert_eq!(format_total_cpu(10.0), "10");
    assert_eq!(format_total_cpu(34.0), "34");
    assert_eq!(format_total_cpu(100.0), "100");
    assert_eq!(format_total_cpu(0.0), "0.0");
}

#[test]
fn processes_total_basis_formats_as_machine_share() {
    let state = TinyState::sampled()
        .with_cores(24)
        .with_options(json!({ "cpu": "total" }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(row.contains("0.5"), "total cell: {row}");
    assert!(!row.contains("12.5%"), "total basis hides the raw value");
}

#[test]
fn processes_both_bases_show_two_columns() {
    let state = TinyState::sampled()
        .with_cores(24)
        .with_options(json!({ "cpu": "both" }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(row.contains("12.5%"), "core cell in row: {row}");
    assert!(row.contains("0.5"), "total cell in row: {row}");
    let header = lines(&term)
        .iter()
        .find(|l| l.contains("PID") && l.contains("Name"))
        .cloned()
        .unwrap_or_default();
    assert!(header.contains("CPU"), "core header present: {header}");
    assert!(header.contains("CPU%"), "total header present: {header}");
}

#[test]
fn processes_core_basis_is_the_default() {
    let state = TinyState::sampled().with_cores(24);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let row = lines(&term)
        .iter()
        .find(|l| l.contains("proc-1"))
        .cloned()
        .unwrap_or_default();
    assert!(row.contains("12.5%"), "core cell by default: {row}");
    assert!(!row.contains("0.5"), "no total cell without `both`: {row}");
}

#[test]
fn processes_name_column_is_always_present_when_it_fits() {
    // The regression the UX7 visual audit found: at the default layout
    // width the Name column must not be dropped.
    let state = TinyState::sampled();
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let header = lines(&term)
        .iter()
        .find(|l| l.contains("PID") && l.contains("Name"))
        .cloned()
        .unwrap_or_default();
    assert!(header.contains("Name"), "header keeps Name: {header}");
    assert!(
        all_text(&term).contains("proc-1"),
        "name cell drawn for the process"
    );
}

#[test]
fn processes_narrow_boxes_show_pid_and_cpu_only() {
    let state = TinyState::sampled();
    let mut term = terminal(20, 10);
    draw(&mut term, &state, Rect::new(0, 0, 20, 10));
    let body = body_lines(&term).join("\n");
    // Name does not fit below the fixed minimum; PID and CPU% remain.
    assert!(!body.contains("Name"), "no name column header");
    assert!(!body.contains("User"), "no user column header");
    assert!(body.contains("12.5%"), "cpu cell drawn: {body}");
    assert!(body.contains('│'), "pid column separated");
}

#[test]
fn processes_columns_toggles_hide_mem_and_user() {
    let state =
        TinyState::sampled().with_options(json!({ "columns": { "memory": false, "user": false } }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("proc-1"));
    assert!(!text.contains("64.00 MB"), "memory column hidden");
    assert!(!text.contains("1000"), "user column hidden");
    let header = lines(&term)
        .iter()
        .find(|l| l.contains("PID"))
        .cloned()
        .unwrap_or_default();
    assert!(
        !header.contains("Mem") && !header.contains("User"),
        "headers dropped: {header}"
    );
}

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
fn processes_search_highlight_paints_the_match() {
    let state = TinyState::sampled().with_query("PROC");
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    assert!(all_text(&term).contains("(filter: PROC)"));
    let buf = term.backend().buffer();
    let mut found = false;
    for (y, row) in lines(&term).iter().enumerate() {
        if row.contains("proc-1") {
            for (x, _) in row.chars().enumerate() {
                let cell = buf.cell((x as u16, y as u16)).expect("cell in row");
                if cell.symbol() != " " && cell.style().bg == Some(slot_color(6)) {
                    assert!(cell.style().add_modifier.contains(Modifier::BOLD));
                    found = true;
                }
            }
        }
    }
    assert!(found, "found highlighted name cells");
}

#[test]
fn processes_selection_row_style_preserved_with_options() {
    let state = TinyState::sampled()
        .with_options(json!({ "cpu": "both" }))
        .with_selected(1);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let buf = term.backend().buffer();
    let mut found = false;
    for (y, row) in lines(&term).iter().enumerate() {
        if row.contains("proc-1") {
            let row_style_ok = (0..row.len().min(60)).all(|x| {
                let cell = buf.cell((x as u16 + 1, y as u16)).expect("cell in row");
                cell.symbol() == " " || cell.style().bg == Some(slot_color(6))
            });
            assert!(row_style_ok, "selected row accent-backed at y={y}: {row}");
            found = true;
        }
    }
    assert!(found, "selected row painted with accent");
}

#[test]
fn processes_zebra_toggle_disable_removes_dim_rows() {
    let mut state = TinyState::sampled();
    let mut second = process(2, 1.0);
    second.name = "proc-2".into();
    state.set_processes(vec![process(1, 12.5), second]);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let buf = term.backend().buffer();
    let zebra_on = lines(&term).iter().enumerate().any(|(y, row)| {
        row.contains("proc-2")
            && buf.cell((2, y as u16)).map(|c| c.style().bg) == Some(Some(slot_color(8)))
    });
    assert!(zebra_on, "zebra row background painted by default");

    let mut state2 = TinyState::sampled().with_options(json!({ "zebra": false }));
    let mut second2 = process(2, 1.0);
    second2.name = "proc-2".into();
    state2.set_processes(vec![process(1, 12.5), second2]);
    let mut term2 = terminal(80, 24);
    draw(&mut term2, &state2, Rect::new(0, 0, 80, 24));
    let zebra_off = !lines(&term2).iter().enumerate().any(|(y, row)| {
        row.contains("proc-2")
            && term2
                .backend()
                .buffer()
                .cell((2, y as u16))
                .map(|c| c.style().bg)
                == Some(Some(slot_color(8)))
    });
    assert!(zebra_off, "zebra disabled removes the dim background");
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

#[test]
fn processes_window_start_keeps_selection_visible() {
    assert_eq!(window_start(0, 200, 20), 0);
    assert_eq!(window_start(3, 200, 20), 0);
    assert_eq!(window_start(100, 200, 20), 90);
    assert_eq!(window_start(50, 200, 20), 40);
    assert_eq!(window_start(199, 200, 20), 180);
    assert_eq!(window_start(195, 200, 20), 180);
    assert_eq!(window_start(7, 10, 20), 0);
    assert_eq!(window_start(0, 0, 20), 0);
}

#[test]
fn processes_viewport_scrolls_through_the_full_list() {
    // 60 processes, a 30-row box: the window must center on the selected
    // item, far enough down that the first process is not visible.
    let mut state = TinyState::empty();
    let procs: Vec<ProcessInfo> = (0..60).map(|i| process(i as u32, 1.0)).collect();
    state.set_processes(procs);
    let selected = state.processes.last().unwrap().pid;
    let state = state.with_selected(selected);
    let mut term = terminal(80, 30);
    draw(&mut term, &state, Rect::new(0, 0, 80, 30));
    let text = all_text(&term);
    assert!(text.contains("proc-59"), "selected item visible: {text}");
    assert!(!text.contains("proc-0"), "window scrolled past the head");
    assert!(
        text.contains("proc-46"),
        "top of the window keeps ~half a screen of context"
    );
    // A scrollbar thumb appears at the right edge of the inner rows.
    let thumb = body_lines(&term).iter().any(|l| l.ends_with('█'));
    assert!(thumb, "scrollbar thumb drawn when windowed");
}

// -----------------------------------------------------------------------
// Network widget (UX7.2)
// -----------------------------------------------------------------------

// -----------------------------------------------------------------------
// UX9.4: user names, program+command columns, per-process cpu spark
// -----------------------------------------------------------------------

mod extra;
