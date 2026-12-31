use crate::tui::packs::shared::util::{sanitize_text, truncate_chars};

#[test]
fn truncate_is_char_safe_and_marks_cuts() {
    assert_eq!(truncate_chars("hello", 3), "he…");
    assert_eq!(truncate_chars("hello", 10), "hello");
    assert_eq!(truncate_chars("", 5), "");
    assert_eq!(truncate_chars("über", 2), "ü…");
}

#[test]
fn sanitize_replaces_wide_and_control_chars() {
    assert_eq!(sanitize_text("abc"), "abc");
    assert_eq!(sanitize_text("a日本b"), "a??b");
    assert_eq!(sanitize_text("a\nb"), "a?b");
    assert_eq!(sanitize_text("emoji🙂"), "emoji?");
}
