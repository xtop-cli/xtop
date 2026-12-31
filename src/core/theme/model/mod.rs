//! Theme data model and its custom (hex-string) deserializer.
//!
//! Theme files (UX8.1 format) carry an explicit `background`/`foreground`
//! pair plus the 16-slot `palette`; files without the explicit pair (legacy
//! third-party themes) fall back to slot 0 / slot 7. Themes are contrast-
//! normalized when loaded (see `contrast.rs`): the shipped file always stays
//! canonical, the in-memory `Theme` is the guaranteed-legible runtime view.

mod convert;
mod deserialize;
mod theme;
mod visitor;

pub(crate) use convert::hex_to_rgb_pub;
pub use theme::Theme;
