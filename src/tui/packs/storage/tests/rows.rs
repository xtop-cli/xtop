use super::support::*;

#[test]
fn storage_rows_are_single_line_and_show_used_total_when_wide() {
    let state = TinyState::sampled_disks(&["/", "/home", "/boot"]);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let body = body_lines(&term);
    let rows: Vec<&String> = body.iter().filter(|l| l.contains('/')).collect();
    assert_eq!(rows.len(), 3, "one row per mount: {rows:?}");
    // UX9.6: wide rows show the used AND free amounts.
    assert!(rows[0].contains("used 50 GB"), "used amount: {}", rows[0]);
    assert!(rows[0].contains("free 200 GB"), "free amount: {}", rows[0]);
    assert!(rows.iter().all(|r| !r.starts_with('…')), "no mangled rows");
}

#[test]
fn storage_compact_rows_at_20_cols_never_overflow() {
    let state = TinyState::sampled_disks(&["/", "/home", "/boot", "/var", "/srv"]);
    let mut term = terminal(20, 10);
    draw(&mut term, &state, Rect::new(0, 0, 20, 10));
    for l in body_lines(&term) {
        assert!(l.chars().count() <= 18, "single logical line: {l}");
    }
    assert!(all_text(&term).contains("%"), "compact rows show percent");
}

#[test]
fn ux9_storage_rows_show_used_and_free_amounts() {
    let state = TinyState::sampled_disks(&["/", "/home", "/boot"]);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let body = body_lines(&term);
    let row = body.iter().find(|l| l.contains('/')).unwrap().clone();
    assert!(row.contains("used 50 GB"), "used amount: {row}");
    assert!(row.contains("free 200 GB"), "free amount: {row}");
}
