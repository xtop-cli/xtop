//! View-control state shared between the kernel state and the UI.
//!
//! Fullscreen targets, input modes and the command palette state.

mod fullscreen;
mod input;
mod palette;
mod sort;

pub use fullscreen::FullScreenWidget;
pub use input::InputMode;
pub use palette::{PaletteEntry, PalettePage, PaletteState};
pub use sort::ProcessSortBy;
