use crate::core::pack::glyph::ChartCharset;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::tui::packs::shared::chart::{draw, Series, Spec};
use crate::tui::packs::shared::util::Painter;

pub(super) fn pts(y: &[f64]) -> Vec<(f64, f64)> {
    y.iter().enumerate().map(|(i, &v)| (i as f64, v)).collect()
}

pub(super) fn series(values: Vec<(f64, f64)>, role: Option<usize>) -> Series<'static> {
    Series {
        values: Box::leak(values.into_boxed_slice()),
        role,
    }
}

pub(super) fn palette() -> [[u8; 3]; 16] {
    let mut p = [[120u8; 3]; 16];
    for (i, entry) in p.iter_mut().enumerate() {
        *entry = [i as u8 * 16; 3];
    }
    p
}

pub(super) fn row(buf: &Buffer, y: u16, width: u16) -> String {
    (0..width)
        .map(|x| {
            buf.cell((x, y))
                .map(|c| c.symbol())
                .unwrap_or(" ")
                .to_string()
        })
        .collect()
}

pub(super) fn fg_at(buf: &Buffer, x: u16, y: u16) -> ratatui::style::Color {
    buf.cell((x, y))
        .map(|c| c.fg)
        .unwrap_or(ratatui::style::Color::Reset)
}

pub(super) fn draw_once(w: u16, h: u16, charset: ChartCharset, spec: &Spec) -> Buffer {
    let mut buf = Buffer::empty(Rect::new(0, 0, w, h));
    let mut painter = Painter::new(&mut buf);
    assert!(draw(
        &mut painter,
        &palette(),
        Rect::new(0, 0, w, h),
        charset,
        spec
    ));
    buf
}
