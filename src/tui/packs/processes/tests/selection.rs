use super::support::*;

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
