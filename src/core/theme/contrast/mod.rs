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

mod color;
#[cfg(test)]
#[path = "../contrast_tests/mod.rs"]
mod contrast_tests;
mod dim;
mod lift;
mod normalize;
mod roles;

#[cfg(test)]
pub(crate) use color::{contrast_ratio, relative_luminance};
pub(crate) use normalize::normalize;
#[cfg(test)]
pub(crate) use roles::MARK_SLOTS;
#[cfg(test)]
pub use roles::{ACCENT_FLOOR, DIM_FLOOR, FG_FLOOR, MARK_FLOOR, ZEBRA_FLOOR};
