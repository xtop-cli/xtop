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

/// The palette slots treated as colored marks on the background (fills,
/// chart lines, series ramp). Slot 0 is the legacy background alias, slot 6
/// is the accent role (its own 3.0 floor), slot 8 is dim (its own floor).
pub(crate) const MARK_SLOTS: [usize; 13] = [1, 2, 3, 4, 5, 7, 9, 10, 11, 12, 13, 14, 15];
