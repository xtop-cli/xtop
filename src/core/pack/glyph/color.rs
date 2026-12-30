/// Convert an `[r, g, b]` palette entry into a ratatui color.
///
/// Returns `Color::Rgb` verbatim; palette entries are already 24-bit RGB
/// triples, so no quantization is applied.
pub fn to_color(palette_entry: [u8; 3]) -> ratatui::style::Color {
    let [r, g, b] = palette_entry;
    ratatui::style::Color::Rgb(r, g, b)
}
