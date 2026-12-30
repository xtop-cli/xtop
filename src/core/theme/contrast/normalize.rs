use crate::core::theme::Theme;

use super::color::relative_luminance;
use super::dim::fix_dim;
use super::lift::lift_until;
use super::roles::{ACCENT_FLOOR, FG_FLOOR, MARK_FLOOR, MARK_SLOTS};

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
