//! Path classification and expansion shared by the developer commands.
//!
//! Windows installs are routinely driven from PowerShell, so a source can be
//! a drive path (`C:\repo`), a UNC share (`\\server\share`) or a `~`-relative
//! path. The kernel also runs under Git Bash, where `HOME` is set on Windows;
//! the home lookup accepts both `HOME` and `USERPROFILE`.

use std::path::{Path, PathBuf};

/// The user's home directory, preferring the platform-native variable.
pub(crate) fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
    }
}

/// Whether an argument denotes a local directory rather than a git URL.
pub(crate) fn is_local_path(value: &str) -> bool {
    if value.starts_with('/') || value.starts_with('.') || value.starts_with('~') {
        return true;
    }
    is_windows_path(value)
}

/// Drive (`C:\x`, `C:relative`) and UNC (`\\server\share`) paths.
fn is_windows_path(value: &str) -> bool {
    if value.starts_with(r"\\") {
        return true;
    }
    let bytes = value.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// Expand a leading `~` or `~/`/`~\` using the platform home directory.
pub(crate) fn expand_tilde(path: &Path) -> PathBuf {
    let Some(raw) = path.to_str() else {
        return path.to_path_buf();
    };
    let Some(rest) = raw.strip_prefix('~') else {
        return path.to_path_buf();
    };
    let rest = if rest.is_empty() {
        rest
    } else if let Some(rest) = rest.strip_prefix('/').or_else(|| rest.strip_prefix('\\')) {
        rest
    } else {
        // `~otheruser` is not a home-relative path we support.
        return path.to_path_buf();
    };
    match home_dir() {
        Some(home) if rest.is_empty() => home,
        Some(home) => home.join(rest),
        None => path.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_paths_are_local() {
        assert!(is_local_path(r"C:\Users\me\widgets"));
        assert!(is_local_path("C:/Users/me/widgets"));
        assert!(is_local_path(r"\\server\share\widgets"));
        assert!(!is_local_path("github.com/xtop-cli/widgets"));
    }

    #[test]
    fn tilde_expands_only_at_the_start() {
        let Some(home) = home_dir() else {
            return;
        };
        assert_eq!(expand_tilde(Path::new("~/widgets")), home.join("widgets"));
        assert_eq!(expand_tilde(Path::new("~")), home);
        assert_eq!(
            expand_tilde(Path::new("~other/widgets")),
            Path::new("~other/widgets")
        );
    }
}
