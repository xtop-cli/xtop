//! Shared process-table layout and text helpers (UX7.3 + UX9.4).
//!
//! The base processes widget and the blocks pack render different surfaces
//! (an in-buffer table with separators vs. ASCII `|` rows), but they share
//! the same column policy: the column set, the right-to-left drop ladder, the
//! flexible Name/Command split, the CPU basis and the resolved user/command
//! text. Keeping those here guarantees both packs always show the same
//! columns at the same widths.

mod layout;
mod text;

pub use layout::*;
pub use text::*;
