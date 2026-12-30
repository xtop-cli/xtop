use crate::core::theme::contrast::{contrast_ratio, relative_luminance, FG_FLOOR};

use super::support::rgb;

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.05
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
