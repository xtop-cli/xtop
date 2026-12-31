use std::path::{Path, PathBuf};

use super::temp::temp_path;

/// Resolved source directory (plus a clone temp dir to clean up).
pub(crate) struct ResolvedSource {
    pub root: PathBuf,
    pub cleanup: Option<PathBuf>,
}

/// Whether `value` is an existing local directory.
pub(crate) fn is_local_dir(value: &str) -> bool {
    Path::new(value).is_dir()
}

/// Whether `value` looks like a git repository URL.
pub(crate) fn is_git_url(value: &str) -> bool {
    ["http://", "https://", "ssh://", "git://", "git@", "file://"]
        .iter()
        .any(|prefix| value.starts_with(prefix))
}

/// Resolve a repo path/URL (and optional layer name/subdir) to a source root.
pub(crate) fn with_optional_name(
    repo: &str,
    name: Option<&str>,
    entry_path: Option<&str>,
) -> anyhow::Result<ResolvedSource> {
    let (root, cleanup) = resolve_repo_root(repo)?;
    let subdir = if let Some(path) = entry_path {
        normalize_rel(path)
    } else if let Some(name) = name {
        entry_subdir(&root, name)
    } else {
        PathBuf::new()
    };
    let root = root.join(subdir);
    Ok(ResolvedSource { root, cleanup })
}

fn resolve_repo_root(repo: &str) -> anyhow::Result<(PathBuf, Option<PathBuf>)> {
    if is_local_dir(repo) {
        return Ok((PathBuf::from(repo), None));
    }
    if !is_git_url(repo) {
        anyhow::bail!("source '{repo}' is not a directory or git URL");
    }
    let temp = temp_path("layer-source", &std::env::temp_dir());
    let status = std::process::Command::new("git")
        .args(["clone", "--depth", "1", "--"])
        .arg(repo)
        .arg(&temp)
        .status()
        .map_err(|error| anyhow::anyhow!("failed to run git: {error}"))?;
    if !status.success() {
        let _ = std::fs::remove_dir_all(&temp);
        anyhow::bail!("git clone failed for {repo}");
    }
    Ok((temp.clone(), Some(temp)))
}

fn entry_subdir(root: &Path, name: &str) -> PathBuf {
    let index_path = root.join("index.json");
    if let Ok(text) = std::fs::read_to_string(&index_path) {
        if let Ok(index) = serde_json::from_str::<super::super::catalog::LayerIndex>(&text) {
            if let Some(entry) = index.entries.iter().find(|entry| entry.name == name) {
                return normalize_rel(&entry.path);
            }
        }
    }
    PathBuf::new()
}

fn normalize_rel(value: &str) -> PathBuf {
    if value.trim().is_empty() || value == "." {
        PathBuf::new()
    } else {
        PathBuf::from(value)
    }
}
