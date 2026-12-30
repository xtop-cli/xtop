use serde::{Deserialize, Serialize};

/// Border look used by widget blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WidgetBorders {
    /// Keep the widget's native set (classic look).
    #[default]
    Native,
    Rounded,
    Double,
    Plain,
    /// Pure ASCII `+-|`.
    Ascii,
}

/// Pure ASCII `+ - |` border frame.
///
/// ratatui's `symbols::border` module no longer ships an ASCII set (its
/// `PLAIN` is the single-line box-drawing frame), so the contract provides
/// the canonical one. Both `WidgetBorders::Plain` and `WidgetBorders::Ascii`
/// map here; packs must not hand-roll their own copy.
pub const ASCII_BORDER: ratatui::symbols::border::Set<'static> = ratatui::symbols::border::Set {
    top_left: "+",
    top_right: "+",
    bottom_left: "+",
    bottom_right: "+",
    vertical_left: "|",
    vertical_right: "|",
    horizontal_top: "-",
    horizontal_bottom: "-",
};

/// Border set for a [`WidgetBorders`] choice.
///
/// Mapping decisions (one border look per ratatui set, no pack-specific
/// divergence):
///
/// - `Native` → `border::PLAIN`, the standard single-line box-drawing frame
///   (`┌─┐│└┘`) and ratatui's own default border set — the classic look a
///   widget draws when it does not override anything.
/// - `Rounded` → `border::ROUNDED` (box drawing with rounded corners).
/// - `Double` → `border::DOUBLE` (double-line box drawing).
/// - `Plain` → [`ASCII_BORDER`] (pure ASCII `+ - |` frame).
/// - `Ascii` → [`ASCII_BORDER`] (same frame; `Ascii` is an explicit config
///   spelling of the same intent).
pub fn border_for(borders: WidgetBorders) -> ratatui::symbols::border::Set<'static> {
    match borders {
        WidgetBorders::Native => ratatui::symbols::border::PLAIN,
        WidgetBorders::Rounded => ratatui::symbols::border::ROUNDED,
        WidgetBorders::Double => ratatui::symbols::border::DOUBLE,
        WidgetBorders::Plain => ASCII_BORDER,
        WidgetBorders::Ascii => ASCII_BORDER,
    }
}
