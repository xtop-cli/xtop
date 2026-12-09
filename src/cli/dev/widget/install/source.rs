//! Widget pack source resolution: local directory, git URL or bare name.

use std::fs;
use std::path::{Path, PathBuf};

use super::super::WIDGETS_REPO;
use crate::cli::dev::source::{
    cleanup, clone_into_unique_tmp, expand_tilde, is_git_url, is_local_path, is_valid_crate_name,
};

/// A resolved pack source: a local directory or a git URL (with its temp
/// clone). URL clones are cleaned up after install; local paths stay.
pub(super) enum Source {
    Local(PathBuf),
    Git {
        url: String,
        tmp: PathBuf,
        name: Option<String>,
    },
}

impl Source {
    pub(super) fn resolve(name_or_url: &str) -> anyhow::Result<Self> {
        let input = name_or_url.trim().trim_end_matches('/');
        if is_local_path(input) {
            let dir = expand_tilde(Path::new(input));
            if !dir.is_dir() {
                anyhow::bail!("path '{}' is not a directory", dir.display());
            }
            return Ok(Self::Local(dir));
        }
        if is_git_url(input) {
            let tmp = clone_into_unique_tmp(input, "widget")?;
            return Ok(Self::Git {
                url: input.to_string(),
                tmp,
                name: None,
            });
        }
        // Bare name: look the pack up in the widgets repo, like plugins.
        let name = input.trim_start_matches("xtop-widget-");
        if !is_valid_crate_name(&format!("xtop-widget-{name}"), "xtop-widget-") {
            anyhow::bail!("invalid widget pack name '{name}'");
        }
        let tmp = clone_into_unique_tmp(WIDGETS_REPO, "widget")?;
        let found = match find_pack_crate(&tmp, name) {
            Ok((_, pkg)) => is_valid_crate_name(&pkg, "xtop-widget-"),
            Err(_) => false,
        };
        if !found {
            cleanup(&tmp);
            anyhow::bail!(
                "Widget pack '{name}' not found in {WIDGETS_REPO}. Packs live under \
                 packs/xtop-widget-<name>; or pass a git URL or a local path."
            );
        }
        Ok(Self::Git {
            url: WIDGETS_REPO.to_string(),
            tmp,
            name: Some(name.to_string()),
        })
    }

    pub(super) fn display(&self) -> String {
        match self {
            Self::Local(dir) => dir.display().to_string(),
            Self::Git { url, .. } => url.clone(),
        }
    }

    /// The package name of the pack crate this source carries.
    pub(super) fn package_name(&self) -> anyhow::Result<String> {
        let (root, hint) = match self {
            Self::Local(dir) => (dir.clone(), String::new()),
            Self::Git { tmp, url, name } => {
                let hint = name.clone().unwrap_or_else(|| {
                    Path::new(url)
                        .file_stem()
                        .and_then(|stem| stem.to_str())
                        .unwrap_or("widget")
                        .trim_start_matches("xtop-widget-")
                        .to_string()
                });
                (tmp.clone(), hint)
            }
        };
        let (crate_dir, _) = find_pack_crate(&root, &hint)?;
        package_name_of(&crate_dir)
            .ok_or_else(|| anyhow::anyhow!("no parseable Cargo.toml at {}", crate_dir.display()))
    }

    pub(super) fn cleanup(&self) -> anyhow::Result<()> {
        if let Self::Git { tmp, .. } = self {
            fs::remove_dir_all(tmp)?;
        }
        Ok(())
    }
}

/// Resolve where the pack crate lives inside a root directory and validate
/// it. Accepts: crate at the root, `packs/xtop-widget-<name>`,
/// `packs/<name>`, `xtop-widget-<name>` and `widgets/xtop-widget-<name>`.
pub(super) fn find_pack_crate(root: &Path, name: &str) -> anyhow::Result<(PathBuf, String)> {
    let named = format!("xtop-widget-{name}");
    if !name.is_empty() && !is_valid_crate_name(&named, "xtop-widget-") {
        anyhow::bail!("invalid widget pack name '{name}'");
    }
    let candidates = [
        root.join("packs").join(&named),
        root.join(&named),
        root.join("packs").join(name),
        root.join("widgets").join(&named),
        root.to_path_buf(), // root crate last
    ];
    for cand in &candidates {
        let manifest = cand.join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let content = fs::read_to_string(&manifest).unwrap_or_default();
        if let Ok(toml) = content.parse::<toml::Value>() {
            if let Some(pkg_name) = toml
                .get("package")
                .and_then(|p| p.get("name"))
                .and_then(|n| n.as_str())
            {
                if is_valid_crate_name(pkg_name, "xtop-widget-") {
                    println!("Found widget pack at {}", cand.display());
                    return Ok((cand.to_path_buf(), pkg_name.to_string()));
                }
            }
        }
    }
    anyhow::bail!(
        "no `xtop-widget-*` package found for '{name}' in {}. \
         Repos need the crate at the root or under packs//widgets/.",
        root.display()
    )
}

/// The package name declared in the Cargo.toml of a crate directory.
fn package_name_of(crate_dir: &Path) -> Option<String> {
    let content = fs::read_to_string(crate_dir.join("Cargo.toml")).ok()?;
    let toml = content.parse::<toml::Value>().ok()?;
    toml.get("package")?
        .get("name")?
        .as_str()
        .map(str::to_string)
}
