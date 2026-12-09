//! Contrast engine (UX8.2): WCAG contrast helpers and the load-time theme
//! normalizer.
//!
//! Every theme that enters the runtime is normalized once, right after
//! parsing (see `loader.rs`). Normalization guarantees the role floors below
//! against the theme's explicit background. The normalizer only ever moves a
//! color toward white or black (deterministic, hue-preserving steps), and it
//! REPLACES the stored palette entries — renderers keep reading
//! `Theme::palette` / the role accessors unchanged. The shipped theme files
//! stay canonical: normalization happens in memory at load.
//!
//! Roles and floors (all measured with the WCAG contrast ratio):
//!
//! | Role | Slot / source | Floor | Note |
//! |---|---|---|---|
//! | foreground text | explicit `foreground` key (legacy: slot 7) | 4.5 | primary text on the background |
//! | accent | slot 6 | 3.0 | titles, headers, key spans (text) |
//! | dim | slot 8 | 3.0 | separators / muted text / zebra stripe against the background |
//! | zebra-row text | foreground over the dim stripe | 3.0 | process-table text painted on odd (dim) rows |
//! | series ramp / accents | slots 1–5, 7, 9–15 | 2.0 | colored marks drawn on the background (fills, chart lines) |
//!
//! The lift direction is decided by the background luminance: dark
//! backgrounds lift toward white, light backgrounds toward black. The dim
//! role and the zebra-row-text role share slot 8 (the stripe) with the
//! foreground painted over it, so both floors cannot always hold at once:
//! zebra-row text always wins. `dim` is raised toward its 3.0 floor only
//! while zebra text stays ≥ 3.0; when no lift is possible without breaking
//! zebra text (the shipped Helsinki/Oslo palettes, whose foreground sits
//! close to the background), dim keeps its canonical value and the stripe
//! stays subtle rather than making text illegible.
use crate::core::theme::Theme;

/// Floor for the foreground text role (WCAG AA for normal text).
pub const FG_FLOOR: f64 = 4.5;
/// Floor for the dim role (separators, muted text, zebra stripes).
pub const DIM_FLOOR: f64 = 3.0;
/// Floor for the accent role (titles, headers, key spans).
pub const ACCENT_FLOOR: f64 = 3.0;
/// Floor for text painted over a zebra (dim) row.
pub const ZEBRA_FLOOR: f64 = 3.0;
/// Floor for colored marks (fills, chart lines) drawn on the background.
pub const MARK_FLOOR: f64 = 2.0;

/// Steps a color may travel before a lift gives up (a color moved 1/4 of the
/// remaining distance per step converges in ~10 steps; the cap only guards
/// pathological inputs).
const MAX_STEPS: usize = 96;

/// WCAG relative luminance of an sRGB color (0.0 black .. 1.0 white).
pub(crate) fn relative_luminance(color: [u8; 3]) -> f64 {
    0.2126 * channel_linear(color[0])
        + 0.7152 * channel_linear(color[1])
        + 0.0722 * channel_linear(color[2])
}

/// WCAG contrast ratio between two colors (1.0 .. 21.0).
pub(crate) fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn channel_linear(c: u8) -> f64 {
    let s = f64::from(c) / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// One small step: move a color 1/4 of the way toward `target`, per channel.
/// Interpolating toward white/black keeps the hue while changing luminance —
/// the "hue-preserving lift" the role floors rely on.
fn step_toward(color: [u8; 3], target: [u8; 3]) -> [u8; 3] {
    [
        step_channel(color[0], target[0]),
        step_channel(color[1], target[1]),
        step_channel(color[2], target[2]),
    ]
}

fn step_channel(c: u8, target: u8) -> u8 {
    let c = f64::from(c);
    let t = f64::from(target);
    (c + (t - c) / 4.0).round().clamp(0.0, 255.0) as u8
}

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
fn move_until(mut color: [u8; 3], target: [u8; 3], ok: impl Fn([u8; 3]) -> bool) -> [u8; 3] {
    for _ in 0..MAX_STEPS {
        if ok(color) {
            break;
        }
        color = step_toward(color, target);
    }
    color
}

/// The palette slots treated as colored marks on the background (fills,
/// chart lines, series ramp). Slot 0 is the legacy background alias, slot 6
/// is the accent role (its own 3.0 floor), slot 8 is dim (its own floor).
pub(crate) const MARK_SLOTS: [usize; 13] = [1, 2, 3, 4, 5, 7, 9, 10, 11, 12, 13, 14, 15];

/// Normalize a loaded theme in place (UX8.2): lift every text/mark role over
/// its floor against the explicit background, then fix zebra-row text.
///
/// Legacy themes (parsed without an explicit `foreground` key, so the field
/// aliases slot 7) get slot 7 synced to the lifted foreground so text drawn
/// straight from the palette slot stays legible too.
pub(crate) fn normalize(theme: &mut Theme) {
    let bg = theme.background;
    let toward_white = relative_luminance(bg) < 0.5;

    // Foreground: primary text role.
    let fg_aliases_slot7 = theme.foreground == theme.palette[7];
    let fg = lift_until(theme.foreground, bg, FG_FLOOR, toward_white);
    theme.foreground = fg;
    if fg_aliases_slot7 {
        theme.palette[7] = fg;
    }

    // Accent text role.
    theme.palette[6] = lift_until(theme.palette[6], bg, ACCENT_FLOOR, toward_white);

    // Dim role (slot 8) — separators / muted text / zebra stripe. Raised
    // toward its 3.0 floor only while zebra-row text (foreground over the
    // stripe) stays at or above its 3.0 floor; when a palette cannot hold
    // both (foreground close to the background), zebra-row text wins and dim
    // keeps the highest value that still clears it (canonical when no lift
    // is possible at all — e.g. the shipped Helsinki/Oslo themes).
    theme.palette[8] = fix_dim(theme.palette[8], bg, fg, toward_white);

    // Colored marks drawn on the background (fills, series lines).
    for &slot in &MARK_SLOTS {
        theme.palette[slot] = lift_until(theme.palette[slot], bg, MARK_FLOOR, toward_white);
    }
}

/// Resolve the dim slot under both the dim floor (against the background)
/// and the zebra-row-text floor (foreground over the dim stripe).
fn fix_dim(dim: [u8; 3], bg: [u8; 3], fg: [u8; 3], toward_white: bool) -> [u8; 3] {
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
    // clears it (the stripe may fade; glyphs never do).
    if contrast_ratio(fg, c) < ZEBRA_FLOOR {
        c = move_until(c, bg, |x| contrast_ratio(fg, x) >= ZEBRA_FLOOR);
    }
    c
}

#[cfg(test)]
#[path = "contrast_tests.rs"]
mod contrast_tests;
