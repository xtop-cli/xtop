use crate::tui::packs::shared::util::{
    gauge_gradient, series_role, temp_color, ROLE_ALERT, ROLE_GOOD, ROLE_WARN, TEMP_WARM_C,
};

#[test]
fn gauge_gradient_thresholds_stay_constant() {
    assert_eq!(gauge_gradient(0.0, 90.0), ROLE_GOOD);
    assert_eq!(gauge_gradient(49.9, 90.0), ROLE_GOOD);
    assert_eq!(gauge_gradient(50.0, 90.0), ROLE_WARN);
    assert_eq!(gauge_gradient(89.9, 90.0), ROLE_WARN);
    assert_eq!(gauge_gradient(90.0, 90.0), ROLE_ALERT);
    assert_eq!(gauge_gradient(90.0, 85.0), ROLE_ALERT);
}

#[test]
fn series_role_cycles_within_the_ramp() {
    assert_eq!(series_role(0), 9);
    assert_eq!(series_role(6), 15);
    assert_eq!(series_role(7), 9);
}
/// Per-slot distinct RGB (mirror of the testkit palette used by the
/// widget crates; core's own unit tests stay testkit-free).
fn palette() -> [[u8; 3]; 16] {
    let mut palette = [[120u8; 3]; 16];
    for (i, entry) in palette.iter_mut().enumerate() {
        *entry = [i as u8 * 16, i as u8 * 16, i as u8 * 16];
    }
    palette
}

fn slot_color(slot_idx: usize) -> ratatui::style::Color {
    ratatui::style::Color::Rgb(
        (slot_idx as u8) * 16,
        (slot_idx as u8) * 16,
        (slot_idx as u8) * 16,
    )
}
#[test]
fn ux8_temp_ramp_anchors_and_mapping() {
    // Anchor ordering (45 < 60 < 80) is documented on the constants.
    let palette = palette();
    // Cool clamp: exactly the good role color.
    assert_eq!(temp_color(&palette, 10.0), slot_color(2));
    // Warm anchor: exactly the warn role color.
    assert_eq!(temp_color(&palette, TEMP_WARM_C), slot_color(3));
    // Hot clamp: exactly the alert role color.
    assert_eq!(temp_color(&palette, 200.0), slot_color(1));
    // Mid-cool 52.5° is a good->warn blend (between 32 and 48).
    let mid = temp_color(&palette, 52.5);
    assert_ne!(mid, slot_color(2));
    assert_ne!(mid, slot_color(3));
}
