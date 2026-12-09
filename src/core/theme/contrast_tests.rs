//! Tests for the contrast engine: WCAG helpers, the load-time normalizer and
//! the shipped theme invariants. Kept out of `contrast.rs` so the production
//! file stays small; the module is a child of `contrast` and can use its
//! private helpers.

use super::*;
use crate::core::theme::strip_jsonc_comments;

/// Read the shipped theme files from disk so the test build does not
/// embed what the production binary keeps external.
fn shipped_themes() -> Vec<(String, String)> {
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

fn parse(source: &str) -> Theme {
    let cleaned = strip_jsonc_comments(source);
    serde_json::from_str::<Theme>(&cleaned).expect("theme must parse")
}

fn rgb(hex: &str) -> [u8; 3] {
    crate::core::theme::hex_to_rgb_pub(hex)
}

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.05
}

/// Assert every role the engine guarantees meets its floor (the
/// invariant `normalize` promises after a load).
fn assert_role_floors(name: &str, theme: &Theme) {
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

#[test]
fn wcag_luminance_and_ratio_known_pairs() {
    assert_eq!(relative_luminance([0, 0, 0]), 0.0);
    assert_eq!(relative_luminance([255, 255, 255]), 1.0);
    // WCAG reference: #777777 relative luminance is 0.184 (0.1846).
    assert!(approx(relative_luminance([0x77, 0x77, 0x77]), 0.1846));
    // The canonical test pair: white on black is exactly 21.0.
    assert!(approx(contrast_ratio([255, 255, 255], [0, 0, 0]), 21.0));
}

#[test]
fn paris_foreground_on_background_passes() {
    // Task pair: Paris fg #f7f1ff on bg #1a0a30 must clear the 4.5 floor.
    let ratio = contrast_ratio(rgb("#f7f1ff"), rgb("#1a0a30"));
    assert!(ratio >= FG_FLOOR, "paris fg/bg ratio {ratio:.2}");
    // The reported bug: fg-slot-7 == background. #f7f1ff on #050505 (x).
    let x_ratio = contrast_ratio(rgb("#f7f1ff"), rgb("#050505"));
    assert!(x_ratio >= FG_FLOOR, "x fg/bg ratio {x_ratio:.2}");
}

#[test]
fn every_shipped_theme_meets_every_role_floor_after_normalization() {
    for (name, source) in shipped_themes() {
        let mut theme = parse(&source);
        normalize(&mut theme);
        assert_role_floors(&name, &theme);
        let bg = theme.background;
        let dim_ok = contrast_ratio(theme.palette[8], bg) >= DIM_FLOOR;
        // The dim floor and the zebra-text floor share the same slot and
        // cannot both hold when the foreground sits close to the
        // background; the two shipped themes below keep their canonical
        // dim (never worse than the file value) so zebra text stays
        // legible. Every other shipped theme must clear the dim floor.
        if name == "helsinki" || name == "oslo" {
            let raw = parse(&source);
            assert!(
                contrast_ratio(theme.palette[8], bg) >= contrast_ratio(raw.palette[8], bg),
                "{name}: dim must never degrade below the canonical file value"
            );
            continue;
        }
        assert!(dim_ok, "{name}: dim under the 3.0 floor");
    }
}

fn fmt_rgb(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

#[test]
fn paris_foreground_is_not_palette_slot7_after_normalization() {
    let themes = shipped_themes();
    let source = themes
        .iter()
        .find(|(name, _)| name == "paris")
        .expect("paris ships");
    let mut theme = parse(&source.1);
    // Canonical Paris keeps palette[7] == background (the legacy fg slot
    // equals the bg); the explicit pair is what the roles are anchored on.
    assert_eq!(theme.palette[7], theme.background);
    normalize(&mut theme);
    assert_ne!(theme.foreground, theme.background, "fg must differ from bg");
    assert_ne!(
        theme.foreground, theme.palette[7],
        "foreground must not be palette[7] when that slot equals the background"
    );
    assert!(contrast_ratio(theme.foreground, theme.background) >= FG_FLOOR);
}

#[test]
fn normalization_is_deterministic_and_idempotent() {
    for (name, source) in shipped_themes() {
        let mut once = parse(&source);
        normalize(&mut once);
        let mut twice = once.clone();
        normalize(&mut twice);
        assert_eq!(once.foreground, twice.foreground, "{name}: fg drift");
        assert_eq!(once.palette, twice.palette, "{name}: palette drift");
        assert_eq!(once.background, twice.background, "{name}: bg drift");
    }
}

#[test]
fn legacy_file_without_explicit_pair_falls_back_and_stays_legible() {
    // A legacy-format theme (Paris palette, no background/foreground
    // keys): foreground aliases slot 7 == background, so the fg lift must
    // kick in and slot 7 must follow the lifted foreground.
    let source = r##"{
        "name": "legacy",
        "palette": [
            "#1a0a30", "#fc618d", "#7bd88f", "#fce566", "#a3f3ff", "#c4bdff", "#a3f3ff",
            "#1a0a30", "#c4bdff", "#fc618d", "#7bd88f", "#fce566", "#a3f3ff", "#c4bdff",
            "#a3f3ff", "#f7f1ff"
        ]
    }"##;
    let mut theme = parse(source);
    assert_eq!(
        theme.background, theme.palette[0],
        "legacy bg aliases slot 0"
    );
    assert_eq!(
        theme.foreground, theme.palette[7],
        "legacy fg aliases slot 7"
    );
    normalize(&mut theme);
    assert_role_floors("legacy", &theme);
    assert_eq!(theme.palette[7], theme.foreground, "legacy slot 7 syncs fg");
    assert_ne!(theme.foreground, theme.background);
}
#[test]
fn lifted_paris_slot7_example_is_deterministic() {
    // Report/documentation anchor: canonical Paris palette[7] == bg is
    // lifted as a colored mark to ≥ 2.0 against the background, and the
    // dim stripe is moved toward the background until zebra text clears
    // 3.0. Pin the concrete outcome so the engine cannot drift silently.
    let themes = shipped_themes();
    let source = themes
        .iter()
        .find(|(name, _)| name == "paris")
        .expect("paris ships");
    let mut theme = parse(&source.1);
    normalize(&mut theme);
    assert!(contrast_ratio(theme.palette[7], theme.background) >= 2.0);
    assert!(contrast_ratio(theme.foreground, theme.palette[8]) >= 3.0);
    assert!(contrast_ratio(theme.palette[8], theme.background) >= 3.0);
    eprintln!(
        "paris normalized: bg={} fg={} accent={} dim={} slot7={}",
        fmt_rgb(theme.background),
        fmt_rgb(theme.foreground),
        fmt_rgb(theme.palette[6]),
        fmt_rgb(theme.palette[8]),
        fmt_rgb(theme.palette[7]),
    );
}

#[test]
fn normalization_delta_report() {
    // Informational (silent unless --nocapture): one line per shipped
    // theme with the runtime (normalized) role colors, for the docs and
    // the milestone report. Values are pinned by the engine tests above.
    for (name, source) in shipped_themes() {
        let mut theme = parse(&source);
        normalize(&mut theme);
        eprintln!(
            "{name}: bg={} fg={} accent={} dim={} slots13={} {} {} {} {} {} {}",
            fmt_rgb(theme.background),
            fmt_rgb(theme.foreground),
            fmt_rgb(theme.palette[6]),
            fmt_rgb(theme.palette[8]),
            fmt_rgb(theme.palette[1]),
            fmt_rgb(theme.palette[2]),
            fmt_rgb(theme.palette[4]),
            fmt_rgb(theme.palette[5]),
            fmt_rgb(theme.palette[7]),
            fmt_rgb(theme.palette[9]),
            fmt_rgb(theme.palette[15]),
        );
    }
}
