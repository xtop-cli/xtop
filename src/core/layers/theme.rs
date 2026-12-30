//! Convert the kernel theme to the theme visible to layers.

use crate::core::theme::Theme;
use xtop_layer_api::LayerTheme;

/// Snapshot the active xtop theme as a layer theme.
pub(crate) fn to_layer_theme(theme: &Theme) -> LayerTheme {
    LayerTheme {
        name: theme.name.clone(),
        background: theme.background,
        foreground: theme.foreground,
        accent: *theme.accent(),
        dim: *theme.dim(),
        palette: theme.palette,
    }
}
