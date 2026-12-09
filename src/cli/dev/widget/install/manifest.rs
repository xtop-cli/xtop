//! Kernel `Cargo.toml` edits for widget-pack installs.

use super::super::{repo_root, LOCAL_WIDGETS_MARKER};
use super::source::Source;
use crate::cli::dev::manifest::add_optional_dependency;
use crate::cli::dev::source::toml_quote;

/// Edit the kernel `Cargo.toml`: optional dep under the local-installs
/// marker + a feature line right after `[features]` (plugin install flow).
pub(super) fn edit_cargo_manifest(pkg: &str, source: &Source, feature: &str) -> anyhow::Result<()> {
    let manifest_path = repo_root().join("Cargo.toml");
    let dep_line = match source {
        Source::Local(dir) => format!(
            "{pkg} = {{ path = {}, optional = true }}",
            toml_quote(&dir.display().to_string())
        ),
        Source::Git { url, .. } => {
            format!("{pkg} = {{ git = {}, optional = true }}", toml_quote(url))
        }
    };
    let feature_line = format!("{feature} = [\"dep:{pkg}\"]");
    add_optional_dependency(
        &manifest_path,
        LOCAL_WIDGETS_MARKER,
        pkg,
        &dep_line,
        &feature_line,
    )
}
