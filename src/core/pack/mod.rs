//! Internal render interface of the kernel's native widget pack.
//!
//! This is kernel-internal code, not a public widget SDK: the native pack and
//! its renderer registration draw against [`WidgetState`]. External widgets
//! use the JSON wire contract in `xtop-addon-api::widget`.
//! This crate defines:
//!
//! - [`state::WidgetState`] — the read-only view a renderer receives.
//! - [`glyph`] — shared glyph choices (chart charsets, border styles) and
//!   the canonical mappings to ratatui (`to_color`, `border_for`,
//!   `marker_for`) every pack imports.
//! - [`WidgetRegistration`] — how packs register renderers by widget name.

pub mod glyph;

mod options;
mod renderer;
mod state;

pub use glyph::{ChartCharset, WidgetBorders};
pub use options::CpuBasis;
pub use renderer::{WidgetRegistration, WidgetRenderer};
pub use state::WidgetState;
