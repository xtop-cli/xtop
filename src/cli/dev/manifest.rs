//! Shared kernel-manifest editing for the developer install commands.

use std::fs;
use std::path::Path;

/// Add an optional dependency row and its matching feature flag to the
/// kernel `Cargo.toml`. The dependency is inserted under `marker` (created
/// below `[dependencies]` when missing); the feature is inserted at the top
/// of `[features]`.
pub(crate) fn add_optional_dependency(
    manifest_path: &Path,
    marker: &str,
    package: &str,
    dependency_line: &str,
    feature_line: &str,
) -> anyhow::Result<()> {
    let content = fs::read_to_string(manifest_path)?;
    let mut new_content = content.clone();

    if content
        .lines()
        .any(|line| line.trim().starts_with(&format!("{package} =")))
    {
        println!("{package} is already a dependency of the kernel.");
    } else {
        if !content.contains(marker) {
            new_content =
                new_content.replace("[dependencies]", &format!("[dependencies]\n{marker}"));
        }
        new_content = new_content.replace(marker, &format!("{marker}\n{dependency_line}"));
    }
    if !content.contains(feature_line) {
        new_content = new_content.replacen("[features]", &format!("[features]\n{feature_line}"), 1);
    }
    fs::write(manifest_path, new_content)?;
    Ok(())
}
