use crate::core::theme::Theme;

pub(crate) fn strip_jsonc_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '/' && i + 1 < chars.len() {
            if chars[i + 1] == '/' {
                i += 2;
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            if chars[i + 1] == '*' {
                i += 2;
                while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                    i += 1;
                }
                i += 2;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Parse one JSONC theme source and normalize it.
///
/// Used by the loader and by the asset downloader before installing a theme.
pub fn parse_theme_source(source: &str) -> Option<Theme> {
    let cleaned = strip_jsonc_comments(source);
    let mut theme = serde_json::from_str::<Theme>(&cleaned).ok()?;
    crate::core::theme::contrast::normalize(&mut theme);
    Some(theme)
}
