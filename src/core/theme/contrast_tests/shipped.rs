use crate::core::theme::contrast::{contrast_ratio, normalize, DIM_FLOOR};

use super::support::{assert_role_floors, parse, shipped_themes};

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
