//! Offscreen terminal helpers for widget render tests.

use ratatui::backend::TestBackend;
use ratatui::style::Color;
use ratatui::Terminal;

pub fn terminal(w: u16, h: u16) -> Terminal<TestBackend> {
    Terminal::new(TestBackend::new(w, h)).expect("test backend terminal")
}

pub fn painted(term: &Terminal<TestBackend>) -> bool {
    term.backend()
        .buffer()
        .content()
        .iter()
        .any(|cell| cell.symbol() != " ")
}

/// Buffer as per-line strings (trailing spaces trimmed) so spot checks
/// can search for labels without depending on padding.
pub fn lines(term: &Terminal<TestBackend>) -> Vec<String> {
    let buf = term.backend().buffer();
    let width = buf.area.width as usize;
    buf.content()
        .chunks(width)
        .map(|row| {
            let mut s: String = row.iter().map(|c| c.symbol()).collect();
            while s.ends_with(' ') {
                s.pop();
            }
            s
        })
        .collect()
}

pub fn all_text(term: &Terminal<TestBackend>) -> String {
    lines(term).join("\n")
}

pub fn color_eq(c: Color, rgb: [u8; 3]) -> bool {
    c == Color::Rgb(rgb[0], rgb[1], rgb[2])
}

/// Body rows of a terminal render: every line inside the frame, with the
/// frame's `│` edges stripped so assertions see pure inner content.
/// (Rows whose right edge was overwritten by overflowing content lose
/// their `│` and are returned verbatim so length checks catch them.)
pub fn body_lines(term: &Terminal<TestBackend>) -> Vec<String> {
    let all = lines(term);
    all.into_iter()
        .filter(|l| !l.starts_with('┌') && !l.starts_with('└'))
        .map(|l| {
            l.strip_prefix('│')
                .and_then(|s| s.strip_suffix('│'))
                .map(str::to_string)
                .unwrap_or_else(|| l.clone())
        })
        .collect()
}

/// The distinct RGB `test_palette` uses for a slot (see `test_palette`).
pub fn slot_color(slot_idx: usize) -> Color {
    Color::Rgb(
        (slot_idx as u8) * 16,
        (slot_idx as u8) * 16,
        (slot_idx as u8) * 16,
    )
}
