use crate::core::layout::model::LayoutDef;

/// Parse one layout definition from raw JSON/JSONC source.
pub fn parse_layout(source: &str) -> Option<LayoutDef> {
    parse_layout_err(source).ok()
}

/// Parse with a human-readable error (for `xtop layout check`).
pub fn parse_layout_err(source: &str) -> Result<LayoutDef, String> {
    let cleaned = strip_jsonc_comments(source);
    serde_json::from_str::<LayoutDef>(&cleaned).map_err(|e| e.to_string())
}

/// Strip JSONC comments (`//` and `/* */`), keeping string literals intact.
pub(super) fn strip_jsonc_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut in_string: Option<char> = None;
    while i < chars.len() {
        let c = chars[i];
        if let Some(quote) = in_string {
            out.push(c);
            if c == '\\' {
                if i + 1 < chars.len() {
                    out.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
            } else if c == quote {
                in_string = None;
            }
            i += 1;
            continue;
        }
        if c == '"' || c == '\'' {
            in_string = Some(c);
            out.push(c);
            i += 1;
            continue;
        }
        if c == '/' && i + 1 < chars.len() {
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
                i = (i + 2).min(chars.len());
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}
