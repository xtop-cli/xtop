use crate::core::render::WidgetState;
use crate::tui::packs::disk_io::render;
use crate::tui::packs::testkit::*;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::Terminal;
use std::collections::VecDeque;
fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`disk_io` failed to render: {e}"));
}

#[test]
fn disk_io_renders_fabricated_speed_rows_single_line() {
    let state = TinyState::sampled_disk_io(&["sda", "sdb", "nvme0n1"]);
    for (w, h) in [(80, 24), (40, 15), (20, 10)] {
        let mut term = terminal(w, h);
        draw(&mut term, &state, Rect::new(0, 0, w, h));
        assert!(painted(&term), "disk_io painted at {w}x{h}");
        for l in body_lines(&term) {
            assert!(
                l.chars().count() <= w as usize - 2,
                "single logical line at {w}x{h}: {l}"
            );
        }
    }
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    for dev in ["sda", "sdb", "nvme0n1"] {
        assert!(text.contains(dev), "device {dev} listed");
    }
    assert!(text.contains("R "), "read rates drawn");
    assert!(text.contains("W "), "write rates drawn");
}

// -----------------------------------------------------------------------
// Memory widget (UX7.2)
// -----------------------------------------------------------------------

#[test]
fn ux8_disk_io_chart_paints_both_direction_roles_from_histories() {
    // Writes lead in the second half so both role colors must appear.
    let mut state = TinyState::sampled_disk_io(&["sda", "sdb", "nvme0n1"]);
    let mut r = VecDeque::new();
    let mut w = VecDeque::new();
    for t in 0..20 {
        r.push_back((t as f64, 1024.0 * (80.0 - t as f64 * 2.0)));
        w.push_back((t as f64, 1024.0 * (10.0 + t as f64 * 3.0)));
    }
    state.disk_read_history = r;
    state.disk_write_history = w;
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains('⣿'), "disk chart braille present: {text}");
    let buf = term.backend().buffer();
    let mut rx_cells = 0;
    let mut tx_cells = 0;
    for cell in buf.content() {
        let s = cell.symbol();
        if matches!(s, "⣀" | "⣰" | "⣶" | "⣿") {
            if color_eq(cell.style().fg.unwrap_or_default(), [64, 64, 64]) {
                rx_cells += 1;
            }
            if color_eq(cell.style().fg.unwrap_or_default(), [80, 80, 80]) {
                tx_cells += 1;
            }
        }
    }
    assert!(rx_cells > 0, "read role paints cells");
    assert!(tx_cells > 0, "write role paints cells");
}

#[test]
fn ux8_disk_io_without_histories_falls_back_to_text_rows() {
    // No aggregate histories (contract default): rows only, no chart
    // reserved — the whole box shows devices.
    let state = TinyState::sampled_disk_io(&["sda", "sdb", "nvme0n1"]);
    for (w, h) in [(80, 24), (40, 15)] {
        let mut term = terminal(w, h);
        draw(&mut term, &state, Rect::new(0, 0, w, h));
        let body = body_lines(&term);
        assert!(body.iter().any(|l| l.contains("sda")), "rows drawn");
        assert!(
            body.iter().all(|l| l.chars().count() <= w as usize - 2),
            "single logical rows at {w}x{h}"
        );
    }
}
