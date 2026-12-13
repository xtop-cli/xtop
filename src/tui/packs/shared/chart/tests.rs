use super::*;
use crate::core::render::glyph::ChartCharset;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Dataset, GraphType};
use ratatui::Terminal;

use crate::tui::packs::shared::util::Painter;

fn pts(y: &[f64]) -> Vec<(f64, f64)> {
    y.iter().enumerate().map(|(i, &v)| (i as f64, v)).collect()
}

fn series(values: Vec<(f64, f64)>, role: Option<usize>) -> Series<'static> {
    Series {
        values: Box::leak(values.into_boxed_slice()),
        role,
    }
}

fn palette() -> [[u8; 3]; 16] {
    let mut p = [[120u8; 3]; 16];
    for (i, entry) in p.iter_mut().enumerate() {
        *entry = [i as u8 * 16; 3];
    }
    p
}

fn row(buf: &Buffer, y: u16, width: u16) -> String {
    (0..width)
        .map(|x| {
            buf.cell((x, y))
                .map(|c| c.symbol())
                .unwrap_or(" ")
                .to_string()
        })
        .collect()
}

fn fg_at(buf: &Buffer, x: u16, y: u16) -> ratatui::style::Color {
    buf.cell((x, y))
        .map(|c| c.fg)
        .unwrap_or(ratatui::style::Color::Reset)
}

fn draw_once(w: u16, h: u16, charset: ChartCharset, spec: &Spec) -> Buffer {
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

#[test]
fn legacy_chart_paints_the_top_border_and_series() {
    let data = pts(&[10.0, 50.0, 90.0]);
    let mut term = Terminal::new(TestBackend::new(16, 4)).expect("test backend terminal");
    term.draw(|frame| {
        let dataset = Dataset::default()
            .marker(ratatui::symbols::Marker::Dot)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(ratatui::style::Color::Rgb(32, 32, 32)))
            .data(&data);
        legacy_chart(
            frame,
            Rect::new(0, 0, 16, 4),
            vec![dataset],
            [0.0, 2.0],
            [0.0, 100.0],
            vec!["0%".into(), "50%".into(), "100%".into()],
            ratatui::style::Color::Rgb(128, 128, 128),
        );
    })
    .expect("legacy chart render");
    let text = term
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(text.contains('─'), "top divider drawn: {text}");
    assert!(text.contains('%'), "axis labels drawn: {text}");
}

// -- one-row mini sparks (UX9.4/9.6) -------------------------------------

fn roles_of(v: f64) -> usize {
    // mirror the widget rule: alert at/over 90, warn at/over 50.
    if v >= 90.0 {
        1
    } else if v >= 50.0 {
        3
    } else {
        2
    }
}

#[test]
fn spark_braille_cells_map_levels_and_roles() {
    // 100% -> full braille cell, alert role; 25% -> bottom braille
    // level, good role; 62% -> three quarters, warn.
    let cells = spark_cells(
        ChartCharset::Braille,
        &[100.0, 25.0, 62.5, 0.0],
        4,
        100.0,
        roles_of,
    );
    assert_eq!(cells, vec![('⣿', 1), ('⣀', 2), ('⣶', 3)]);
}

#[test]
fn spark_block_charset_uses_eight_levels() {
    let cells = spark_cells(
        ChartCharset::Block,
        &[100.0, 50.0, 12.5],
        3,
        100.0,
        roles_of,
    );
    assert_eq!(cells, vec![('█', 1), ('▄', 3), ('▁', 2)]);
}

#[test]
fn spark_compresses_long_series_by_bucket_peaks() {
    // 12 samples into 4 cells: buckets of 3, peaks win.
    let vals: Vec<f64> = (0..12).map(|i| i as f64 * 8.0).collect();
    let cells = spark_cells(ChartCharset::Braille, &vals, 4, 100.0, roles_of);
    assert_eq!(cells, vec![('⣀', 2), ('⣰', 2), ('⣶', 3), ('⣿', 3)]);
}

#[test]
fn spark_short_series_leaves_trailing_cells_empty() {
    let cells = spark_cells(ChartCharset::Braille, &[30.0], 4, 100.0, roles_of);
    assert_eq!(cells, vec![('⣀', 2)]);
}
