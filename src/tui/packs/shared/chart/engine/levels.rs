//! Glyph levels and sub-row counts for the chart engine glyph families.

/// Braille glyphs for 0..=4 lit sub-rows within one text row (bottom-up):
/// `⣀` = bottom dot row, `⣰` = bottom half, `⣶` = three quarters, `⣿` = full.
pub(in crate::tui::packs::shared::chart) const BRAILLE_LEVELS: [char; 5] =
    [' ', '⣀', '⣰', '⣶', '⣿'];

/// Block glyphs for 0..=8 lit sub-rows (eighths of a text row, bottom-up).
pub(in crate::tui::packs::shared::chart) const BLOCK_LEVELS: [char; 9] =
    [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Sub-rows per text row for each glyph family.
pub(in crate::tui::packs::shared::chart) const BRAILLE_PER_ROW: usize = 4;
pub(in crate::tui::packs::shared::chart) const BLOCK_PER_ROW: usize = 8;
