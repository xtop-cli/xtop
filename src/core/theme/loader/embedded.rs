use crate::core::theme::Theme;

fn make_theme(name: &str, background: &str, foreground: &str, colors: [&str; 16]) -> Theme {
    let mut palette = [[0u8; 3]; 16];
    for (i, h) in colors.iter().enumerate() {
        palette[i] = crate::core::theme::hex_to_rgb_pub(h);
    }
    Theme {
        name: name.to_string(),
        background: crate::core::theme::hex_to_rgb_pub(background),
        foreground: crate::core::theme::hex_to_rgb_pub(foreground),
        palette,
    }
}

pub(super) fn default_theme() -> Theme {
    // Canonical "x" (owner palette source; mirrors assets/themes/x.jsonc).
    make_theme(
        "x",
        "#050505",
        "#f7f1ff",
        [
            "#0a0a0a", "#fc618d", "#7bd88f", "#fce566", "#fd9353", "#948ae3", "#5ad4e6", "#f7f1ff",
            "#0f0f0f", "#fc618d", "#7bd88f", "#fce566", "#fd9353", "#948ae3", "#5ad4e6", "#f7f1ff",
        ],
    )
}

#[cfg(test)]
pub fn builtin_themes() -> Vec<Theme> {
    let mut themes = vec![default_theme()];
    crate::core::theme::contrast::normalize(&mut themes[0]);
    themes
}
