//! Theme and layout name validation for `xtop config set`.

pub(super) fn validate_theme(name: &str) -> anyhow::Result<()> {
    if crate::core::theme::load_all_themes()
        .iter()
        .any(|theme| theme.name == name)
    {
        return Ok(());
    }
    anyhow::bail!("unknown theme '{name}'; install it with 'xtop theme download {name}'")
}

pub(super) fn validate_layout(name: &str) -> anyhow::Result<()> {
    if crate::bootstrap::load_layout_defs()
        .iter()
        .any(|layout| layout.name == name)
    {
        return Ok(());
    }
    anyhow::bail!("unknown layout '{name}'; install it with 'xtop layout download \"{name}\"'")
}
