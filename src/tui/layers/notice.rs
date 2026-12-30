//! Bottom-line status/error notice for the layer view.

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::Frame;
use xtop_layer_api::scene::ThemeColor;
use xtop_layer_api::LayerTheme;

use super::styles;

pub(super) fn render(f: &mut Frame, area: Rect, message: &str, theme: &LayerTheme) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let y = area.bottom().saturating_sub(1);
    let width = area.width as usize;
    let text: String = message
        .chars()
        .take(width)
        .collect::<String>()
        .replace('\n', " ");
    let padded = format!("{text:<width$}");
    let style = Style::default()
        .fg(styles::color(theme, ThemeColor::Background))
        .bg(styles::color(theme, ThemeColor::Indexed(3)));
    f.buffer_mut().set_string(area.x, y, padded, style);
}
