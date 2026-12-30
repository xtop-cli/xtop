use super::color::{contrast_ratio, step_toward, MAX_STEPS};

/// Lift `color` until it reaches `floor` against `anchor`, stepping toward
/// white when `toward_white` is true, toward black otherwise.
pub(crate) fn lift_until(
    mut color: [u8; 3],
    anchor: [u8; 3],
    floor: f64,
    toward_white: bool,
) -> [u8; 3] {
    let target = if toward_white { [255; 3] } else { [0; 3] };
    for _ in 0..MAX_STEPS {
        if contrast_ratio(color, anchor) >= floor {
            break;
        }
        color = step_toward(color, target);
    }
    color
}

/// Move `color` toward `target` in steps until `ok` holds (used for the zebra
/// pass: the dim stripe moves toward the background until the foreground text
/// over it clears the zebra floor).
pub(super) fn move_until(
    mut color: [u8; 3],
    target: [u8; 3],
    ok: impl Fn([u8; 3]) -> bool,
) -> [u8; 3] {
    for _ in 0..MAX_STEPS {
        if ok(color) {
            break;
        }
        color = step_toward(color, target);
    }
    color
}
