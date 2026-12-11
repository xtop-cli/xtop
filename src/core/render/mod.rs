//! Kernel-local widget renderer contract.
//!
//! This module is the internalized copy of `xtop-widget-api`. The published
//! crate stays available for external widget packs; the kernel keeps its own
//! copy so it no longer links the contract crate. Types, derives, serde and
//! method signatures are unchanged.
//!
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
