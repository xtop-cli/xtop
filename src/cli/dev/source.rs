//! Shared source helpers for the developer install commands.
//!
//! `xtop plugin install` and `xtop widget install` accept bare names, git
//! URLs and local paths, generate Cargo manifest entries and clone repos.
//! Those rules live here so the two installers cannot drift apart on
//! validation.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cli::platform;

/// Whether an argument is a git URL rather than a local path or bare name.
pub(crate) fn is_git_url(value: &str) -> bool {
    if value.starts_with('-')
        || value
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '"' || c == '\\')
    {
        return false;
    }
    if let Some(pos) = value.find("://") {
        let scheme = &value[..pos];
        let mut chars = scheme.chars();
        let starts_ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
        let rest_ok = chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
        return starts_ok && rest_ok;
    }
    value.starts_with("github.com/") || value.starts_with("git@")
}

/// Whether an argument denotes a local directory (including Windows paths).
pub(crate) fn is_local_path(value: &str) -> bool {
    platform::is_local_path(value)
}

/// Expand a leading `~`/`~/`/`~\` against the user's home directory.
pub(crate) fn expand_tilde(path: &Path) -> PathBuf {
    platform::expand_tilde(path)
}

/// Quote one string as a TOML basic string, escaping quotes, backslashes and
/// control characters. Keeps git URLs and local paths from breaking out of
/// the generated `Cargo.toml` entry.
pub(crate) fn toml_quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Cargo package names are ASCII alphanumerics plus `-`/`_`. Validating the
/// suffix keeps a hostile manifest from injecting TOML or Rust source.
pub(crate) fn is_valid_crate_name(name: &str, prefix: &str) -> bool {
    name.len() <= 64
        && name.starts_with(prefix)
        && name.strip_prefix(prefix).is_some_and(|rest| {
            !rest.is_empty()
                && rest
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
}

/// Clone a repo into a fresh, unique temporary directory.
///
/// The directory name includes the process id and a nanosecond timestamp so
/// concurrent installs (or a crashed previous run) can never share a path.
/// The returned path must be removed by the caller via [`cleanup`].
pub(crate) fn clone_into_unique_tmp(repo_url: &str, label: &str) -> anyhow::Result<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!("xtop-{label}-{}-{stamp}", std::process::id()));
    println!("Cloning {repo_url} ...");
    let status = Command::new("git")
        .args([
            "clone",
            "--depth",
            "1",
            "--filter=blob:none",
            "--sparse",
            "--",
        ])
        .arg(repo_url)
        .arg(&tmp)
        .status()
        .map_err(|error| anyhow::anyhow!("failed to run git: {error}"))?;
    if !status.success() {
        cleanup(&tmp);
        anyhow::bail!("git clone failed");
    }
    Ok(tmp)
}

/// Best-effort removal of a temporary clone.
pub(crate) fn cleanup(tmp: &Path) {
    let _ = fs::remove_dir_all(tmp);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_and_path_detection() {
        assert!(is_git_url("https://github.com/xtop-cli/widgets"));
        assert!(is_git_url("git@github.com:me/xtop-widget-x.git"));
        assert!(is_git_url("github.com/xtop-cli/widgets"));
        assert!(!is_git_url("--upload-pack=evil"));
        assert!(!is_git_url("https://github.com/x y"));
        assert!(!is_git_url("https://github.com/x\"y"));

        assert!(is_local_path("/home/me/widgets"));
        assert!(is_local_path("./widgets-dev/xtop-widget-x"));
        assert!(is_local_path("~/code/xtop-widget-x"));
        assert!(is_local_path(r"C:\Users\me\widgets"));
        assert!(is_local_path("C:/Users/me/widgets"));
        assert!(is_local_path(r"\\server\share\widgets"));
        assert!(!is_local_path("github.com/xtop-cli/widgets"));
    }

    #[test]
    fn crate_names_and_toml_quoting_are_safe() {
        assert!(is_valid_crate_name("xtop-widget-demo", "xtop-widget-"));
        assert!(is_valid_crate_name("xtop-widget-disk_io", "xtop-widget-"));
        assert!(!is_valid_crate_name("xtop-widget-", "xtop-widget-"));
        assert!(!is_valid_crate_name(
            "xtop-widget-x\"; evil = true",
            "xtop-widget-"
        ));
        assert_eq!(toml_quote("https://x/y"), "\"https://x/y\"");
        assert_eq!(toml_quote("C:\\x\\y"), "\"C:\\\\x\\\\y\"");
        assert_eq!(toml_quote("a\"b"), "\"a\\\"b\"");
    }
}
