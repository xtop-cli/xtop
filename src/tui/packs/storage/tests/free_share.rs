use super::support::*;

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
