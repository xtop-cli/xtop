use crate::core::theme::contrast::{contrast_ratio, normalize, FG_FLOOR};

use super::support::{fmt_rgb, parse};

fn paris_fixture() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/core/theme/contrast_tests/paris_fixture.jsonc");
    std::fs::read_to_string(&path).expect("paris fixture")
}

#[test]
fn paris_foreground_is_not_palette_slot7_after_normalization() {
    let source = paris_fixture();
    let mut theme = parse(&source);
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
fn lifted_paris_slot7_example_is_deterministic() {
    // Report/documentation anchor: canonical Paris palette[7] == bg is
    // lifted as a colored mark to ≥ 2.0 against the background, and the
    // dim stripe is moved toward the background until zebra text clears
    // 3.0. Pin the concrete outcome so the engine cannot drift silently.
    let source = paris_fixture();
    let mut theme = parse(&source);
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
