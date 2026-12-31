use crate::core::theme::contrast::{
    contrast_ratio, ACCENT_FLOOR, FG_FLOOR, MARK_FLOOR, MARK_SLOTS, ZEBRA_FLOOR,
};
use crate::core::theme::{strip_jsonc_comments, Theme};

/// Read the shipped theme files from disk so the test build does not
/// embed what the production binary keeps external.
pub(super) fn shipped_themes() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/themes");
    let mut themes = Vec::new();
    for entry in std::fs::read_dir(dir).expect("themes dir") {
        let path = entry.expect("theme entry").path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("jsonc") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .expect("theme name")
            .to_string();
        let source = std::fs::read_to_string(&path).expect("read theme");
        themes.push((name, source));
    }
    themes.sort();
    themes
}

pub(super) fn parse(source: &str) -> Theme {
    let cleaned = strip_jsonc_comments(source);
    serde_json::from_str::<Theme>(&cleaned).expect("theme must parse")
}

pub(super) fn rgb(hex: &str) -> [u8; 3] {
    crate::core::theme::hex_to_rgb_pub(hex)
}

pub(super) fn fmt_rgb(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// Assert every role the engine guarantees meets its floor (the
/// invariant `normalize` promises after a load).
pub(super) fn assert_role_floors(name: &str, theme: &Theme) {
    let bg = theme.background;
    assert!(
        contrast_ratio(theme.foreground, bg) >= FG_FLOOR,
        "{name}: fg {} vs bg {} is {:.2} < {FG_FLOOR}",
        fmt_rgb(theme.foreground),
        fmt_rgb(bg),
        contrast_ratio(theme.foreground, bg)
    );
    assert!(
        contrast_ratio(theme.palette[6], bg) >= ACCENT_FLOOR,
        "{name}: accent under the 3.0 floor"
    );
    // Zebra-row text: foreground painted over the dim stripe. This is
    // the invariant the engine never trades away.
    assert!(
        contrast_ratio(theme.foreground, theme.palette[8]) >= ZEBRA_FLOOR,
        "{name}: zebra-row text under the 3.0 floor"
    );
    for &slot in &MARK_SLOTS {
        assert!(
            contrast_ratio(theme.palette[slot], bg) >= MARK_FLOOR,
            "{name}: mark slot {slot} under the 2.0 floor"
        );
    }
}
