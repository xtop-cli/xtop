use std::fs;
use std::path::{Path, PathBuf};

use crate::core::config::{self, Config};
use crate::core::theme;

use super::embedded::{self, BASE_THEME_NAME, BASE_THEME_SOURCE};

/// One file produced by [`generate_base_config`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeededPath {
    pub path: PathBuf,
    pub created: bool,
}

/// Directory holding user themes.
pub fn themes_dir() -> PathBuf {
    theme::themes_dir()
}

/// Directory holding user layouts.
pub fn layouts_dir() -> PathBuf {
    config::config_dir().join("layouts")
}

/// Seed the embedded base assets without printing or failing.
///
/// Files are created only when missing; user edits are never overwritten.
/// This is the automatic first-run path used by the TUI and CLI commands.
pub fn ensure_default_assets() {
    let _ = seed_base_assets();
}

/// Create `config.json`, the base theme and the primary layout if missing.
///
/// This backs the explicit `--gen-config` flag. It reports every path so the
/// caller can distinguish newly created files from files already present.
pub fn generate_base_config() -> anyhow::Result<Vec<SeededPath>> {
    let mut seeded = seed_base_assets()?;

    let config_path = config::config_path();
    let created = if config_path.exists() {
        false
    } else {
        config::save_config(&Config::default()).map_err(|error| {
            anyhow::anyhow!("failed to write {}: {error}", config_path.display())
        })?;
        true
    };
    seeded.insert(
        0,
        SeededPath {
            path: config_path,
            created,
        },
    );
    Ok(seeded)
}

fn seed_base_assets() -> anyhow::Result<Vec<SeededPath>> {
    let mut seeded = Vec::new();
    let themes = themes_dir();
    seeded.push(seed_file(
        &themes.join(format!("{BASE_THEME_NAME}.jsonc")),
        BASE_THEME_SOURCE,
    )?);
    let layouts = layouts_dir();
    for &(name, source) in embedded::base_layout_sources() {
        seeded.push(seed_file(&layouts.join(format!("{name}.jsonc")), source)?);
    }
    Ok(seeded)
}

fn seed_file(path: &Path, content: &str) -> anyhow::Result<SeededPath> {
    if path.exists() {
        return Ok(SeededPath {
            path: path.to_path_buf(),
            created: false,
        });
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| anyhow::anyhow!("failed to create {}: {error}", parent.display()))?;
    }
    fs::write(path, content)
        .map_err(|error| anyhow::anyhow!("failed to write {}: {error}", path.display()))?;
    Ok(SeededPath {
        path: path.to_path_buf(),
        created: true,
    })
}
