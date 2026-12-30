use ratatui::style::Color;

use xtop_addon_api::EffectColor;

pub(super) fn effect_color(color: Color) -> EffectColor {
    match color {
        Color::Reset => EffectColor::Reset,
        Color::Indexed(index) => EffectColor::Indexed(index),
        Color::Rgb(r, g, b) => EffectColor::Rgb(r, g, b),
        Color::Black => EffectColor::Indexed(0),
        Color::Red => EffectColor::Indexed(1),
        Color::Green => EffectColor::Indexed(2),
        Color::Yellow => EffectColor::Indexed(3),
        Color::Blue => EffectColor::Indexed(4),
        Color::Magenta => EffectColor::Indexed(5),
        Color::Cyan => EffectColor::Indexed(6),
        Color::Gray => EffectColor::Indexed(7),
        Color::DarkGray => EffectColor::Indexed(8),
        Color::LightRed => EffectColor::Indexed(9),
        Color::LightGreen => EffectColor::Indexed(10),
        Color::LightYellow => EffectColor::Indexed(11),
        Color::LightBlue => EffectColor::Indexed(12),
        Color::LightMagenta => EffectColor::Indexed(13),
        Color::LightCyan => EffectColor::Indexed(14),
        Color::White => EffectColor::Indexed(15),
    }
}

pub(super) fn ratatui_color(color: EffectColor) -> Color {
    match color {
        EffectColor::Reset => Color::Reset,
        EffectColor::Indexed(index) => Color::Indexed(index),
        EffectColor::Rgb(r, g, b) => Color::Rgb(r, g, b),
    }
}
