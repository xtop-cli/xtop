//! `xtop widget install`: register a widget pack from a repo (or a local
//! path) as an optional Cargo dependency + feature flag and add it to the
//! compile-time pack catalog, so the engine can render it.
//!
//! Mirrors `xtop plugin install`: a self-modifying-source workflow that
//! edits the kernel's own files (root `Cargo.toml` + the pack catalog in
//! `src/tui/layout/pack_table.rs`) and runs `cargo check`. It never enables
//! the new feature by default — the user opts in by adding it to the
//! `[features]` default list (or building with `--features`) and rebuilding.

use super::repo_root;

mod manifest;
mod pack_table;
mod source;
#[cfg(test)]
mod tests;

use source::Source;

pub(crate) fn cmd_widget_install(name_or_url: &str) -> anyhow::Result<()> {
    // Resolve the pack crate and its source (local dir, git URL, or a bare
    // name in the xtop-cli/widgets repo).
    let source = Source::resolve(name_or_url)?;
    let pkg = match source.package_name() {
        Ok(pkg) => pkg,
        Err(error) => {
            let _ = source.cleanup();
            return Err(error);
        }
    };
    if !crate::cli::dev::source::is_valid_crate_name(&pkg, "xtop-widget-") {
        let _ = source.cleanup();
        anyhow::bail!(
            "package '{pkg}' is not a widget pack: expected a name starting with `xtop-widget-`"
        );
    }
    let label = pkg
        .strip_prefix("xtop-widget-")
        .expect("validated widget package name");
    let feature = format!("widget-{label}");
    let crate_ident = pkg.replace('-', "_");

    // 1. Cargo.toml: optional dependency + feature flag (plugin pattern).
    manifest::edit_cargo_manifest(&pkg, &source, &feature)?;

    // 2. Pack catalog: one PACK_TABLE row + one cfg-gated registry arm.
    pack_table::edit_pack_table(label, &feature, &crate_ident)?;

    // 3. Cleanup and verify the manifest resolves.
    let _ = source.cleanup();
    println!("Verifying with `cargo check` ...");
    let status = std::process::Command::new("cargo")
        .args(["check"])
        .current_dir(repo_root())
        .status()
        .map_err(|e| anyhow::anyhow!("cargo check failed: {e}"))?;
    if !status.success() {
        anyhow::bail!("`cargo check` failed; check the pack's compatibility.");
    }

    println!();
    println!("Widget pack '{pkg}' installed successfully.");
    println!("  Source: {}", source.display());
    println!("  Feature flag: {feature} (NOT enabled by default)");
    println!("  Pack label: {label} (use it in style.pack / style.widgets.<name>.pack)");
    println!("  Enable it: add '{feature}' to the [features] default list");
    println!("  in {:?} and rebuild.", repo_root().join("Cargo.toml"));
    Ok(())
}
