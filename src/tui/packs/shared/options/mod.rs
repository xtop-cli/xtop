//! Parse helpers for per-widget layout `options` objects (DR-UX1).
//!
//! Shared by the widget crates and the `xtop-widget-blocks` pack.
//!
//! Layout nodes may carry an `options` JSON object (kept verbatim by the
//! `xtop-layout` model); the kernel exposes the object of the widget being
//! rendered through [`crate::core::pack::WidgetState::widget_options`]. This
//! module turns those JSON values into the documented choices the base pack
//! renderers switch on.
//!
//! **The recognized keys, defaults and examples live in `docs/widgets.md`
//! (section "Layout options per widget") — that file is the canonical
//! reference.** Rule of thumb: unknown keys and malformed values are ignored
//! (the renderer keeps its default), because `None`/absent options must
//! always reproduce the pre-options rendering byte for byte (DR-UX2).
//!
//! The `xtop-widget-blocks` pack imports this module (it is a workspace
//! member of the same repository); see `xtop-widget-blocks/src/lib.rs`.

mod chart;
mod cores;
mod value;

pub use chart::CpuChart;
#[allow(unused_imports)]
pub use cores::{core_selection, parse_core_spec, CoreSelection};
pub use value::{all_or_names, boolean, name_list, string};

#[cfg(test)]
mod tests;
