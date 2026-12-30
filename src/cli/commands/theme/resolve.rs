//! Theme name resolution against installed themes.

use crate::core::theme::load_all_themes;

pub(super) fn resolve_theme(name: &str) -> anyhow::Result<String> {
    let themes = load_all_themes();
    if let Some(theme) = themes.iter().find(|t| t.name == name) {
        return Ok(theme.name.clone());
    }
    let mut available: Vec<&str> = themes.iter().map(|t| t.name.as_str()).collect();
    available.sort_unstable();
    anyhow::bail!(
        "unknown theme '{name}'\navailable themes: {}\nRun 'xtop theme download {name}' to install it from the catalog.",
        available.join(", ")
    )
}
