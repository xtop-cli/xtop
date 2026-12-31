use crate::core::pack::glyph::ChartCharset;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::tui::packs::shared::chart::{draw, Spec};
use crate::tui::packs::shared::util::Painter;

use super::canvas::{draw_once, fg_at, palette, pts, row, series};

#[test]
fn dot_and_bar_charsets_are_not_engine_handled() {
    for charset in [ChartCharset::Dot, ChartCharset::Bar] {
        let s = series(pts(&[10.0, 50.0]), None);
        let spec = Spec {
            series: &[s],
            y_max: 100.0,
            alert_at: 90.0,
        };
        let mut buf = Buffer::empty(Rect::new(0, 0, 4, 2));
        let mut painter = Painter::new(&mut buf);
        assert!(!draw(
            &mut painter,
            &palette(),
            Rect::new(0, 0, 4, 2),
            charset,
            &spec
        ));
    }
}

#[test]
fn flat_half_series_draws_block_ramp_at_expected_height() {
    // One text row (sparkline mode) is the "flat 50%" example: level 4/8
    // must render `▄` in every column, warn-colored (50% of the axis).
    for charset in [ChartCharset::Braille, ChartCharset::Block] {
        let s = series(pts(&[50.0; 8]), None);
        let spec = Spec {
            series: &[s],
            y_max: 100.0,
            alert_at: 90.0,
        };
        let buf = draw_once(4, 1, charset, &spec);
        assert_eq!(row(&buf, 0, 4), "▄▄▄▄");
        for x in 0..4 {
            assert_eq!(fg_at(&buf, x, 0), ratatui::style::Color::Rgb(48, 48, 48));
        }
    }
}

#[test]
fn braille_two_row_chart_uses_four_subrows_per_row() {
    // 8 sub-rows total; a flat 75% series lights the bottom row fully
    // (⣿) and the lower half of the top row (⣰).
    let s = series(pts(&[75.0; 8]), None);
    let spec = Spec {
        series: &[s],
        y_max: 100.0,
        alert_at: 90.0,
    };
    let buf = draw_once(4, 2, ChartCharset::Braille, &spec);
    // y=1 (bottom): full braille cell; y=0 (top): bottom half.
    assert_eq!(row(&buf, 1, 4), "⣿⣿⣿⣿");
    assert_eq!(row(&buf, 0, 4), "⣰⣰⣰⣰");
}

#[test]
fn block_charset_uses_eight_heights_per_row() {
    // 75% on two rows: 16 sub-rows -> 12 lit: full bottom row (█) plus a
    // half block (▄) on the top row.
    let s = series(pts(&[75.0; 4]), None);
    let spec = Spec {
        series: &[s],
        y_max: 100.0,
        alert_at: 90.0,
    };
    let buf = draw_once(2, 2, ChartCharset::Block, &spec);
    assert_eq!(row(&buf, 1, 2), "██");
    assert_eq!(row(&buf, 0, 2), "▄▄");
}
