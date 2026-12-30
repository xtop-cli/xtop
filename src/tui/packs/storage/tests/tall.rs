use super::support::*;

#[test]
fn ux8_storage_tall_boxes_render_per_disk_blocks() {
    let state = TinyState::sampled_disks(&["/", "/home", "/boot"]);
    let mut term = terminal(60, 16);
    draw(&mut term, &state, Rect::new(0, 0, 60, 16));
    let text = all_text(&term);
    assert!(text.contains('/'), "mounts drawn");
    // Tall mode: every mount gets a Used/Avail bar block (>= 3 rows).
    let body = body_lines(&term);
    let mount_rows = body
        .iter()
        .filter(|l| l.starts_with('/') && !l.starts_with("//"))
        .count();
    assert_eq!(mount_rows, 3, "one mount line per disk: {body:?}");
    let bar_rows = body
        .iter()
        .filter(|l| l.starts_with('U') || l.starts_with('A'))
        .count();
    assert_eq!(bar_rows, 6, "U and A bars per disk: {body:?}");

    // Short boxes keep the single-line rows.
    let mut term2 = terminal(60, 5);
    draw(&mut term2, &state, Rect::new(0, 0, 60, 5));
    let body2 = body_lines(&term2);
    assert!(
        body2.iter().all(|l| l.chars().count() <= 58),
        "single logical rows in short boxes"
    );
}

#[test]
fn ux9_tall_storage_blocks_show_amounts_on_the_mount_line() {
    let state = TinyState::sampled_disks(&["/", "/home", "/boot"]);
    let mut term = terminal(60, 16);
    draw(&mut term, &state, Rect::new(0, 0, 60, 16));
    let text = all_text(&term);
    assert!(
        text.contains("used 50 GB"),
        "amounts in tall blocks: {text}"
    );
    assert!(text.contains("free 200 GB"), "free amount in tall blocks");
    assert!(text.contains('U') && text.contains('A'), "U/A bars kept");
}
