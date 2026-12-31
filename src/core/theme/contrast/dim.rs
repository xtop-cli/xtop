use super::color::{contrast_ratio, step_toward, MAX_STEPS};
use super::lift::move_until;
use super::roles::{DIM_FLOOR, ZEBRA_FLOOR};

/// Resolve the dim slot under both the dim floor (against the background)
/// and the zebra-row-text floor (foreground over the dim stripe).
pub(super) fn fix_dim(dim: [u8; 3], bg: [u8; 3], fg: [u8; 3], toward_white: bool) -> [u8; 3] {
    // Pass 1: raise dim against the background while zebra text stays ≥ 3.0.
    let target = if toward_white { [255; 3] } else { [0; 3] };
    let mut c = dim;
    for _ in 0..MAX_STEPS {
        if contrast_ratio(c, bg) >= DIM_FLOOR {
            break;
        }
        let next = step_toward(c, target);
        if contrast_ratio(fg, next) < ZEBRA_FLOOR {
            break;
        }
        c = next;
    }
    // Pass 2: zebra text still below its floor (dim too close to the
    // foreground) — move the stripe toward the background until the text
    // clears it (the stripe may dim; glyphs never do).
    if contrast_ratio(fg, c) < ZEBRA_FLOOR {
        c = move_until(c, bg, |x| contrast_ratio(fg, x) >= ZEBRA_FLOOR);
    }
    c
}
