use super::styles;
use xtop_layer_api::scene::{SceneStyle, ThemeColor};
use xtop_layer_api::LayerTheme;

#[test]
fn theme_styles_resolve_roles_and_attributes() {
    let mut theme = LayerTheme {
        name: "test".into(),
        background: [1, 2, 3],
        foreground: [10, 20, 30],
        accent: [40, 50, 60],
        dim: [70, 80, 90],
        palette: [[0; 3]; 16],
    };
    theme.palette[5] = [5, 5, 5];
    let style = styles::scene_style(None, &theme);
    assert_eq!(style.fg, Some(ratatui::style::Color::Rgb(10, 20, 30)));
    assert_eq!(style.bg, Some(ratatui::style::Color::Rgb(1, 2, 3)));
    let styled = SceneStyle {
        fg: Some(ThemeColor::Accent),
        bg: Some(ThemeColor::Indexed(5)),
        bold: true,
        ..SceneStyle::default()
    };
    let style = styles::scene_style(Some(&styled), &theme);
    assert_eq!(style.fg, Some(ratatui::style::Color::Rgb(40, 50, 60)));
    assert_eq!(style.bg, Some(ratatui::style::Color::Rgb(5, 5, 5)));
    assert!(style.add_modifier.contains(ratatui::style::Modifier::BOLD));
    let selected = styles::selected(&theme);
    assert_eq!(selected.bg, Some(ratatui::style::Color::Rgb(40, 50, 60)));
}
