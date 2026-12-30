//! Theme loading: embedded default theme and user themes.
//!
//! Every theme is contrast-normalized right after parsing (UX8.2): the
//! shipped/user files always stay canonical, the in-memory `Theme` is the
//! guaranteed-legible runtime view (see `contrast` for the role floors).

mod directory;
mod embedded;
mod jsonc;
#[cfg(test)]
mod tests;

pub use directory::{load_all_themes, themes_dir};
#[cfg(test)]
pub use embedded::builtin_themes;
pub use jsonc::parse_theme_source;
#[cfg(test)]
pub(crate) use jsonc::strip_jsonc_comments;
