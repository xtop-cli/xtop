use super::support::*;

#[test]
fn memory_wide_rows_keep_percent_bar_and_detail_apart() {
    let state = TinyState::sampled();
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let body = body_lines(&term);
    let ram = body
        .iter()
        .find(|l| l.contains("50%"))
        .cloned()
        .unwrap_or_default();
    assert!(ram.contains("50%"), "percent text present: {ram}");
    // UX9.6: the wide RAM row carries the used AND free amounts.
    assert!(ram.contains("used 8.0 GB"), "used amount present: {ram}");
    assert!(ram.contains("free 7.0 GB"), "free amount present: {ram}");
    let sep = ram.find('%').unwrap();
    assert!(
        ram[sep + 1..].contains('█'),
        "bar after the percent cell, no overlap: {ram}"
    );
}

#[test]
fn memory_summary_line_below_min_width() {
    let state = TinyState::sampled();
    let mut term = terminal(12, 8);
    draw(&mut term, &state, Rect::new(0, 0, 12, 8));
    let text = all_text(&term);
    assert!(text.contains("RAM"), "summary shows ram: {text}");
    assert!(text.contains("SWP"), "summary shows swap: {text}");
}

#[test]
fn ux8_memory_available_row_sits_between_ram_and_swap() {
    let state = TinyState::sampled(); // used 50%, available 50% of 16 GB
    let mut term = terminal(60, 12);
    draw(&mut term, &state, Rect::new(0, 0, 60, 12));
    let body = body_lines(&term);
    let find = |label: &str| body.iter().position(|l| l.starts_with(label));
    let ram = find("RAM").expect("RAM row");
    let avl = find("AVL").expect("available row");
    let swp = find("SWP").expect("swap row");
    assert!(
        avl > ram && avl < swp,
        "rows order RAM < AVL < SWP: {body:?}"
    );
    let avail_row = &body[avl];
    assert!(avail_row.contains('█'), "available bar drawn: {avail_row}");
    assert!(
        avail_row.contains("8.0/16"),
        "available detail drawn: {avail_row}"
    );

    // The `sections` option can hide the available row again.
    let hidden = TinyState::sampled().with_options(json!({ "sections": ["memory", "swap"] }));
    let mut term2 = terminal(60, 12);
    draw(&mut term2, &hidden, Rect::new(0, 0, 60, 12));
    let body2 = body_lines(&term2);
    assert!(
        !body2.iter().any(|l| l.starts_with("AVL")),
        "available hidden by sections: {body2:?}"
    );
}

#[test]
fn ux9_ram_and_swap_rows_show_used_and_free_amounts() {
    let state = TinyState::sampled(); // 16 GB, used 8, free 7, swap 2/0.25
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let body = body_lines(&term);
    let ram = body.iter().find(|l| l.starts_with("RAM")).unwrap().clone();
    assert!(ram.contains("used 8.0 GB"), "ram used amount: {ram}");
    assert!(ram.contains("free 7.0 GB"), "ram free amount: {ram}");
    let swp = body.iter().find(|l| l.starts_with("SWP")).unwrap().clone();
    assert!(swp.contains("used 256 MB"), "swap used amount: {swp}");
    assert!(swp.contains("free 1.00 GB"), "swap free amount: {swp}");
}
