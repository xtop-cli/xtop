use crate::core::theme::contrast::normalize;

use super::support::{assert_role_floors, parse, shipped_themes};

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
