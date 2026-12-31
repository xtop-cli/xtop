use crate::core::pack::glyph::{border_for, to_color};
use crate::core::pack::WidgetBorders;
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders};
use xtop_addon_api::widget as c;

pub(super) fn style_for(fg: Option<c::Color>, bg: Option<c::Color>) -> Style {
    let mut style = Style::default();
    if let Some(color) = fg {
        style = style.fg(to_color(color));
    }
    if let Some(color) = bg {
        style = style.bg(to_color(color));
    }
    style
}

pub(super) fn block_for(
    border: c::Border,
    title: Option<&str>,
    fg: Option<c::Color>,
    bg: Option<c::Color>,
) -> Block<'static> {
    let borders = match border {
        c::Border::Native => WidgetBorders::Native,
        c::Border::Rounded => WidgetBorders::Rounded,
        c::Border::Double => WidgetBorders::Double,
        c::Border::Plain => WidgetBorders::Plain,
        c::Border::Ascii => WidgetBorders::Ascii,
    };
    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_set(border_for(borders))
        .style(style_for(fg, bg));
    if let Some(title) = title {
        block = block.title(title.to_string());
    }
    block
}
