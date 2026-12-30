use crate::core::pack::glyph::ChartCharset;

use crate::tui::packs::shared::chart::spark_cells;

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
