use super::support::*;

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
