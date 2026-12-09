//! `xtop plugin install`: register a plugin from a repo as an optional git
//! dependency + feature flag in the kernel `Cargo.toml`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::cli::dev::manifest::add_optional_dependency;
use crate::cli::dev::source::{
    cleanup, clone_into_unique_tmp, is_git_url, is_valid_crate_name, toml_quote,
};

use super::{repo_root, LOCAL_PLUGINS_MARKER, PLUGINS_REPO};

pub(crate) fn cmd_plugin_install(name_or_url: &str) -> anyhow::Result<()> {
    // Resolve the plugin package and its source repo.
    let (pkg_name, source_repo, tmp) = if is_git_url(name_or_url) {
        let repo = name_or_url;
        let tmp = clone_into_unique_tmp(repo, "plugin")?;
        let stem = Path::new(repo)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("plugin")
            .trim_start_matches("xtop-plugin-");
        let (_, pkg) = match find_plugin_crate(&tmp, stem) {
            Ok(found) => found,
            Err(error) => {
                cleanup(&tmp);
                return Err(error);
            }
        };
        (pkg, repo, tmp)
    } else {
        let name = name_or_url.trim().trim_start_matches("xtop-plugin-");
        if !is_valid_crate_name(&format!("xtop-plugin-{name}"), "xtop-plugin-") {
            anyhow::bail!("invalid plugin name '{name}'");
        }
        let tmp = clone_into_unique_tmp(PLUGINS_REPO, "plugin")?;
        if !tmp
            .join("plugins")
            .join(format!("xtop-plugin-{name}"))
            .is_dir()
        {
            cleanup(&tmp);
            anyhow::bail!(
                "Plugin '{name}' not found in {PLUGINS_REPO}. \
                 Available plugins live under plugins/xtop-plugin-<name>."
            );
        }
        (format!("xtop-plugin-{name}"), PLUGINS_REPO, tmp)
    };
    let feat_name = pkg_name.replace('-', "_");

    // Register a git dependency + feature flag in the kernel Cargo.toml.
    let manifest_path = repo_root().join("Cargo.toml");
    let dep_line = format!(
        "{pkg_name} = {{ git = {}, optional = true }}",
        toml_quote(source_repo)
    );
    let feature_line = format!("{feat_name} = [\"dep:{pkg_name}\"]");
    add_optional_dependency(
        &manifest_path,
        LOCAL_PLUGINS_MARKER,
        &pkg_name,
        &dep_line,
        &feature_line,
    )?;

    // Cleanup and verify the manifest resolves.
    cleanup(&tmp);
    println!("Verifying with `cargo check` ...");
    let status = std::process::Command::new("cargo")
        .args(["check"])
        .current_dir(repo_root())
        .status()
        .map_err(|e| anyhow::anyhow!("cargo check failed: {e}"))?;
    if !status.success() {
        anyhow::bail!("`cargo check` failed; check the plugin's compatibility.");
    }

    println!();
    println!("Plugin '{pkg_name}' installed successfully.");
    println!("  Source: {source_repo}");
    println!("  Feature flag: {feat_name} (NOT enabled by default)");
    println!("  Enable it: add '{feat_name}' to the [features] default list");
    println!("  in {manifest_path:?} and rebuild.");
    Ok(())
}

/// Resolve where the plugin crate lives inside a cloned repo and its package
/// name. Accepts: crate at repo root, or `plugins/xtop-plugin-<name>`,
/// `plugins/<name>` or `crates/<name>` subdirectories.
fn find_plugin_crate(tmp: &Path, name: &str) -> anyhow::Result<(PathBuf, String)> {
    if !name.is_empty() && !is_valid_crate_name(&format!("xtop-plugin-{name}"), "xtop-plugin-") {
        anyhow::bail!("invalid plugin name '{name}'");
    }
    let candidates = [
        tmp.join("plugins").join(format!("xtop-plugin-{name}")),
        tmp.join("plugins").join(name),
        tmp.join("crates").join(format!("xtop-plugin-{name}")),
        tmp.join("crates").join(name),
        tmp.to_path_buf(), // root crate last
    ];
    for cand in &candidates {
        let manifest = cand.join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let content = fs::read_to_string(&manifest).unwrap_or_default();
        if let Ok(toml) = content.parse::<toml::Value>() {
            if let Some(pkg) = toml.get("package").and_then(|p| p.get("name")) {
                if let Some(pkg_name) = pkg.as_str() {
                    if is_valid_crate_name(pkg_name, "xtop-plugin-") {
                        println!("Found plugin at {}", cand.display());
                        return Ok((cand.to_path_buf(), pkg_name.to_string()));
                    }
                }
            }
        }
    }
    anyhow::bail!(
        "No `xtop-plugin-*` package found for '{name}' in {}. \
         URL installs need the crate at the repo root or in plugins//crates/.",
        tmp.display()
    )
}

#[cfg(test)]
mod tests {
    use crate::cli::dev::source::{is_git_url, is_valid_crate_name, toml_quote};

    #[test]
    fn rejects_option_injection_and_bad_names() {
        assert!(is_git_url("https://github.com/xtop-cli/plugins"));
        assert!(is_git_url("git@github.com:me/xtop-plugin-x.git"));
        assert!(is_git_url("github.com/me/xtop-plugin-x"));
        assert!(!is_git_url("--upload-pack=evil"));
        assert!(!is_git_url("https://github.com/x y"));

        assert!(is_valid_crate_name("xtop-plugin-demo", "xtop-plugin-"));
        assert!(!is_valid_crate_name("xtop-plugin-", "xtop-plugin-"));
        assert!(!is_valid_crate_name(
            "xtop-plugin-x\"] [build-dependencies]",
            "xtop-plugin-"
        ));
        assert_eq!(
            toml_quote("https://github.com/xtop-cli/plugins"),
            "\"https://github.com/xtop-cli/plugins\""
        );
    }
}
