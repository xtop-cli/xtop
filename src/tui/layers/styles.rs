//! Color/style resolution from layer scene theme roles to ratatui styles.

use ratatui::style::{Color, Modifier, Style};
use xtop_addon_api::widget::Border;
use xtop_layer_api::scene::{SceneStyle, ThemeColor};
use xtop_layer_api::LayerTheme;

use crate::core::pack::glyph::border_for;
use crate::core::pack::WidgetBorders;

pub(crate) fn rgb(color: [u8; 3]) -> Color {
    Color::Rgb(color[0], color[1], color[2])
}

pub(crate) fn color(theme: &LayerTheme, slot: ThemeColor) -> Color {
    rgb(theme.resolve(slot))
}

pub(crate) fn base(theme: &LayerTheme) -> Style {
    Style::default()
        .fg(rgb(theme.foreground))
        .bg(rgb(theme.background))
}

fn to_style(value: &SceneStyle, theme: &LayerTheme) -> Style {
    let mut style = base(theme);
    if let Some(fg) = value.fg {
        style = style.fg(color(theme, fg));
    }
    if let Some(bg) = value.bg {
        style = style.bg(color(theme, bg));
    }
    if value.bold {
        style = style.add_modifier(Modifier::BOLD);
    }
    if value.italic {
        style = style.add_modifier(Modifier::ITALIC);
    }
    if value.underlined {
        style = style.add_modifier(Modifier::UNDERLINED);
    }
    if value.dim {
        style = style.add_modifier(Modifier::DIM);
    }
    style
}

pub(crate) fn scene_style(style: Option<&SceneStyle>, theme: &LayerTheme) -> Style {
    match style {
        Some(style) => to_style(style, theme),
        None => base(theme),
    }
}

pub(crate) fn role(theme: &LayerTheme, slot: ThemeColor) -> Style {
    let value = SceneStyle {
        fg: Some(slot),
        ..SceneStyle::default()
    };
    to_style(&value, theme)
}

pub(crate) fn selected(theme: &LayerTheme) -> Style {
    Style::default()
        .fg(rgb(theme.background))
        .bg(rgb(theme.accent))
        .add_modifier(Modifier::BOLD)
}

pub(crate) fn borders(border: Option<Border>) -> WidgetBorders {
    match border {
        Some(Border::Rounded) => WidgetBorders::Rounded,
        Some(Border::Double) => WidgetBorders::Double,
        Some(Border::Plain) => WidgetBorders::Plain,
        Some(Border::Ascii) => WidgetBorders::Ascii,
        Some(Border::Native) | None => WidgetBorders::Native,
    }
}

pub(crate) fn border_set(border: Option<Border>) -> ratatui::symbols::border::Set<'static> {
    border_for(borders(border))
}

pub(crate) fn panel_style(style: Option<&SceneStyle>, theme: &LayerTheme) -> Style {
    scene_style(style, theme)
}
