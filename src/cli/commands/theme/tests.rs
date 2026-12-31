//! Tests for theme name resolution.

use super::resolve::resolve_theme;

#[test]
fn builtin_theme_resolves() {
    assert_eq!(resolve_theme("x").unwrap(), "x");
}

#[test]
fn unknown_theme_lists_available_names_and_download_hint() {
    let err = resolve_theme("no-such-theme").unwrap_err().to_string();
    assert!(err.contains("unknown theme 'no-such-theme'"));
    assert!(
        err.contains("x"),
        "available list must include the built-in"
    );
    assert!(err.contains("xtop theme download no-such-theme"));
}
