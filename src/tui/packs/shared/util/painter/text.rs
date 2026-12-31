//! Single-cell text helpers for fixed-column rendering.
// ---------------------------------------------------------------------------
// Text helpers for single-cell (width-1) rendering
// ---------------------------------------------------------------------------

/// True when `c` occupies exactly one terminal column in the model the
/// renderers assume (ASCII + box drawing + braille + block glyphs).
///
/// Combining marks, CJK, full-width forms and emoji occupy two columns (or
/// zero) and would break the fixed-column row layouts, so model text
/// (`sanitize_text`) replaces them with `?` rather than misaligning a row.
fn is_single_column(c: char) -> bool {
    let cp = c as u32;
    let combining = (0x0300..=0x036f).contains(&cp)
        || (0x1ab0..=0x1aff).contains(&cp)
        || (0x1dc0..=0x1dff).contains(&cp)
        || (0x20d0..=0x20ff).contains(&cp)
        || (0xfe00..=0xfe0f).contains(&cp)
        || (0xfe20..=0xfe2f).contains(&cp);
    let wide = (0x1100..=0x115f).contains(&cp)
        || (0x2e80..=0x303e).contains(&cp)
        || (0x3041..=0x33ff).contains(&cp)
        || (0x3400..=0x4dbf).contains(&cp)
        || (0x4e00..=0x9fff).contains(&cp)
        || (0xa000..=0xa4cf).contains(&cp)
        || (0xa960..=0xa97f).contains(&cp)
        || (0xac00..=0xd7a3).contains(&cp)
        || (0xf900..=0xfaff).contains(&cp)
        || (0xfe10..=0xfe19).contains(&cp)
        || (0xfe30..=0xfe6f).contains(&cp)
        || (0xff00..=0xff60).contains(&cp)
        || (0xffe0..=0xffe6).contains(&cp)
        || (0x1f000..=0x1faff).contains(&cp)
        || (0x1f1e6..=0x1f1ff).contains(&cp)
        || (0x20000..=0x3fffd).contains(&cp)
        || cp == 0x200d; // zero-width joiner
    !(c.is_control() || combining || wide)
}

/// Replace every character that is not one terminal column wide (or a
/// control code) with `?`, so fixed-column rows never misalign on model text
/// (process names, mounts, interface names, users).
pub fn sanitize_text(text: &str) -> String {
    text.chars()
        .map(|c| if is_single_column(c) { c } else { '?' })
        .collect()
}

/// Truncate sanitized text to `width` columns; a cut string ends with `…`.
///
/// Returns fewer than `width` chars when `width` is 0 or the text is empty;
/// the ellipsis is *not* counted against `width` (it replaces the tail, so
/// the caller must reserve one column for it when the text may be cut).
pub fn truncate_chars(text: &str, width: usize) -> String {
    let clean = sanitize_text(text);
    let mut chars = clean.chars();
    if width == 0 {
        return String::new();
    }
    let prefix: String = chars.by_ref().take(width).collect();
    if chars.next().is_some() {
        // The caller reserved `width` columns including the ellipsis slot
        // when it expects one; otherwise the ellipsis may widen the string
        // by one, which is the documented trade-off for a visible cut mark.
        let mut out: String = prefix.chars().take(width.saturating_sub(1)).collect();
        out.push('…');
        out
    } else {
        prefix
    }
}
