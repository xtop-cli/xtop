use serde::{Deserialize, Serialize};

/// Character set used by chart widgets (history lines).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ChartCharset {
    /// Braille dots (high detail, default).
    #[default]
    Braille,
    /// Braille dot markers.
    Dot,
    /// Solid blocks.
    Block,
    /// Half-height blocks.
    HalfBlock,
    /// Vertical bars.
    Bar,
}

/// Chart marker for a [`ChartCharset`] choice.
///
/// The mapping mirrors the ratatui marker of the same name:
/// `Braille` → [`ratatui::symbols::Marker::Braille`],
/// `Dot` → [`ratatui::symbols::Marker::Dot`],
/// `Block` → [`ratatui::symbols::Marker::Block`],
/// `HalfBlock` → [`ratatui::symbols::Marker::HalfBlock`],
/// `Bar` → [`ratatui::symbols::Marker::Bar`]. Packs that need a different
/// glyph for the same config must not re-implement the table; they diverge
/// deliberately and document why.
pub fn marker_for(charset: ChartCharset) -> ratatui::symbols::Marker {
    match charset {
        ChartCharset::Braille => ratatui::symbols::Marker::Braille,
        ChartCharset::Dot => ratatui::symbols::Marker::Dot,
        ChartCharset::Block => ratatui::symbols::Marker::Block,
        ChartCharset::HalfBlock => ratatui::symbols::Marker::HalfBlock,
        ChartCharset::Bar => ratatui::symbols::Marker::Bar,
    }
}
