use crate::core::render::WidgetState;
use crate::tui::packs::storage::render;
use crate::tui::packs::testkit::*;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::Terminal;
use serde_json::json;
fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`storage` failed to render: {e}"));
}

#[test]
fn extended_disk_details_render_kind_and_inodes() {
    let mut state = TinyState::sampled_disks(&["/"]);
    state
        .snap
        .details
        .disks
        .push(crate::core::plugin_contract::model::DiskDetails {
            mount_point: "/".into(),
            kind: "SSD".into(),
            inodes_percent: Some(42.0),
            ..Default::default()
        });
    let mut term = terminal(100, 10);
    draw(&mut term, &state, Rect::new(0, 0, 100, 10));
    let text = all_text(&term);
    assert!(text.contains("SSD"), "disk kind: {text}");
    assert!(text.contains("ino 42%"), "inode usage: {text}");
}

#[test]
fn storage_disk_selection_restricts_rows() {
    let state = TinyState::sampled_disks(&["/", "/home", "/boot"])
        .with_options(json!({ "disks": ["/", "/boot"] }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("/boot"), "boot row drawn: {text}");
    assert!(!text.contains("/home"), "unselected mount hidden");
}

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
fn storage_unknown_mounts_fall_back_to_all() {
    let state =
        TinyState::sampled_disks(&["/", "/home"]).with_options(json!({ "disks": ["/missing"] }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    assert!(all_text(&term).contains("/home"));
}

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

// -----------------------------------------------------------------------
// UX9.6: per-disk used AND free amounts with the free-share braille bar
// -----------------------------------------------------------------------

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

#[test]
fn ux9_free_share_braille_bar_colors_by_headroom() {
    // A disk with 80% free in single-line mode (many mounts force one
    // row per mount): braille bar cells at the good role; the glyph
    // height reflects the free share.
    let mounts: [&str; 14] = [
        "/mnt0", "/mnt1", "/mnt2", "/mnt3", "/mnt4", "/mnt5", "/mnt6", "/mnt7", "/mnt8", "/mnt9",
        "/mnt10", "/mnt11", "/mnt12", "/mnt13",
    ];
    let state = TinyState::sampled_disks(&mounts);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let buf = term.backend().buffer();
    let mut good_cells = 0;
    let mut any_braille = false;
    for (y, line) in lines(&term).iter().enumerate() {
        if line.contains("/mnt0") {
            for (x, ch) in line.chars().enumerate() {
                if matches!(ch, '⣀' | '⣰' | '⣶' | '⣿') {
                    any_braille = true;
                    let cell = buf.cell((x as u16, y as u16)).unwrap();
                    if color_eq(cell.style().fg.unwrap_or_default(), [32, 32, 32]) {
                        good_cells += 1;
                    }
                }
            }
        }
    }
    assert!(any_braille, "free braille bar present");
    assert!(good_cells >= 4, "plenty of free space reads good");
}

#[test]
fn ux9_storage_free_braille_drops_on_narrow_rows() {
    // Narrow single-line rows: amounts/bar tiers degrade, no braille.
    let state = TinyState::sampled_disks(&["/", "/home"]);
    for (w, h) in [(40, 15), (20, 10)] {
        let mut term = terminal(w, h);
        draw(&mut term, &state, Rect::new(0, 0, w, h));
        let body = body_lines(&term);
        for l in body {
            assert!(
                l.chars().count() <= w as usize - 2,
                "row inside frame at {w}: {l}"
            );
            assert!(
                !l.contains('⣿') && !l.contains('⣰'),
                "no braille spark in narrow rows: {l}"
            );
        }
    }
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
