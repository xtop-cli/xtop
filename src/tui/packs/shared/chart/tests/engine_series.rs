use crate::core::pack::glyph::ChartCharset;

use crate::tui::packs::shared::chart::Spec;

use super::canvas::{draw_once, fg_at, pts, row, series};

#[test]
fn multi_series_column_takes_the_highest_series_color() {
    // RX (role 4) peaks above TX (role 5) in the right half. The cell
    // color follows the highest top: RX wins where RX is higher
    // (column 5: 40 vs 20; column 7: 90 vs 30).
    let rx = series(pts(&[0.0, 0.0, 0.0, 0.0, 10.0, 40.0, 60.0, 90.0]), Some(4));
    let tx = series(
        pts(&[0.0, 5.0, 10.0, 20.0, 20.0, 20.0, 20.0, 30.0]),
        Some(5),
    );
    let spec = Spec {
        series: &[rx, tx],
        y_max: 100.0,
        alert_at: 90.0,
    };
    let buf = draw_once(8, 1, ChartCharset::Braille, &spec);
    assert_eq!(fg_at(&buf, 5, 0), ratatui::style::Color::Rgb(64, 64, 64));
    assert_eq!(fg_at(&buf, 7, 0), ratatui::style::Color::Rgb(64, 64, 64));
}

#[test]
fn tx_wins_where_it_is_higher() {
    let rx = series(pts(&[0.0, 5.0, 10.0]), Some(4));
    let tx = series(pts(&[0.0, 60.0, 20.0]), Some(5));
    let spec = Spec {
        series: &[rx, tx],
        y_max: 100.0,
        alert_at: 90.0,
    };
    let buf = draw_once(3, 1, ChartCharset::Braille, &spec);
    // Column 1: tx 60 vs rx 5 -> TX color (slot 5).
    assert_eq!(fg_at(&buf, 1, 0), ratatui::style::Color::Rgb(80, 80, 80));
}

#[test]
fn columns_interpolate_between_sparse_samples() {
    // 3 samples across 8 columns: the interpolant builds the whole
    // mountain (10 -> 60 -> 10); bucket peaks only ever add to it.
    let y = [10.0, 60.0, 10.0];
    let s = series(pts(&y), None);
    let spec = Spec {
        series: &[s],
        y_max: 100.0,
        alert_at: 90.0,
    };
    let buf = draw_once(8, 1, ChartCharset::Braille, &spec);
    // Levels per column (of 8): 10,24,39,53,53,39,24,10 -> 1,2,3,4,4,3,2,1.
    assert_eq!(row(&buf, 0, 8), "▁▂▃▅▄▃▂▁");
    // The 4/8 cells sit exactly at 50% of the axis: warn-colored.
    assert_eq!(fg_at(&buf, 4, 0), ratatui::style::Color::Rgb(48, 48, 48));
    assert_eq!(fg_at(&buf, 0, 0), ratatui::style::Color::Rgb(32, 32, 32));
}

#[test]
fn columns_keep_bucket_peaks_when_samples_share_a_column() {
    // 12 samples across 4 columns; column 0 holds samples 0..3 whose
    // peak (90) must win over the interpolant at the column center.
    let y = [
        10.0, 90.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 10.0, 10.0,
    ];
    let s = series(pts(&y), None);
    let spec = Spec {
        series: &[s],
        y_max: 100.0,
        alert_at: 90.0,
    };
    let buf = draw_once(4, 1, ChartCharset::Braille, &spec);
    // Column peaks: 90 -> level 7 (▇, warn), 70 -> 6 (▆, warn),
    // 90 -> 7 (▇), 10 -> 1 (▁, good).
    assert_eq!(row(&buf, 0, 4), "▇▆▇▁");
    assert_eq!(fg_at(&buf, 0, 0), ratatui::style::Color::Rgb(48, 48, 48));
    assert_eq!(fg_at(&buf, 2, 0), ratatui::style::Color::Rgb(48, 48, 48));
    assert_eq!(fg_at(&buf, 3, 0), ratatui::style::Color::Rgb(32, 32, 32));
}
