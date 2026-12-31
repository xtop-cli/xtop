//! Generic table scene node rendering.

use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::Frame;
use xtop_layer_api::scene::{SceneStyle, TableColumn, TableNode, TableRow, ThemeColor};
use xtop_layer_api::LayerTheme;

use super::super::styles;
use super::table_util::{place, widths};

pub(super) fn render(f: &mut Frame, area: Rect, node: &TableNode, theme: &LayerTheme) {
    render_rows(
        f,
        area,
        &node.columns,
        &node.rows,
        node.selected,
        node.style.as_ref(),
        theme,
    );
}

pub(crate) fn render_rows(
    f: &mut Frame,
    area: Rect,
    columns: &[TableColumn],
    rows: &[TableRow],
    selected: Option<usize>,
    style: Option<&SceneStyle>,
    theme: &LayerTheme,
) {
    if area.width == 0 || area.height == 0 || columns.is_empty() {
        return;
    }
    let base = styles::scene_style(style, theme);
    let header_style = styles::role(theme, ThemeColor::Accent).add_modifier(Modifier::BOLD);
    let selected_style = styles::selected(theme);
    let widths = widths(columns, area.width);
    draw_row(
        f,
        area,
        area.y,
        columns
            .iter()
            .map(|column| column.title.as_str())
            .collect::<Vec<_>>()
            .as_slice(),
        columns,
        &widths,
        header_style,
    );
    let mut y = area.y.saturating_add(1);
    for (index, row) in rows.iter().enumerate() {
        if y >= area.bottom() {
            break;
        }
        let row_style = if selected == Some(index) {
            selected_style
        } else {
            base
        };
        let texts: Vec<String> = row.cells.iter().map(|cell| cell.text.clone()).collect();
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        draw_row(f, area, y, &refs, columns, &widths, row_style);
        y = y.saturating_add(1);
    }
}

pub(crate) fn draw_row(
    f: &mut Frame,
    area: Rect,
    y: u16,
    cells: &[&str],
    columns: &[TableColumn],
    widths: &[u16],
    style: ratatui::style::Style,
) {
    let mut x = area.x;
    for (index, width) in widths.iter().enumerate() {
        let text = cells.get(index).copied().unwrap_or("");
        let align = columns
            .get(index)
            .map(|column| column.align)
            .unwrap_or_default();
        let fitted = place(text, *width, align);
        f.buffer_mut().set_string(x, y, fitted, style);
        x = x.saturating_add(*width);
        if x >= area.right() {
            break;
        }
    }
}
