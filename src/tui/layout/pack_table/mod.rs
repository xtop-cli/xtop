//! Compile-time widget catalog: one source of truth for the packs the render
//! engine enumerates (see [`compiled_packs`]).
//!
//! The base pack is the kernel's native renderer: a single `base` widget
//! drawn by [`crate::tui::base`] from the sinf snapshot. Optional rows pair a
//! Cargo `feature` with a pack `label` users write into `style.pack` /
//! `style.widgets.<name>.pack`; a row joins the `packs` map only when its
//! feature is enabled. Runtime widget addons and plugins provide every other
//! name: plugins keep precedence over packs, and unresolved names are
//! reported once per process by the render engine.
//!
//! Optional rows are compile-time extension points for kernel developers.
//! Runtime widget addons are installed under `<config>/widget/<id>/` and
//! never edit this table or the kernel `Cargo.toml`; `xtop widget install`
//! installs those runtime addons.

mod registry;
mod resolve;
mod table;

pub(crate) use registry::compiled_packs;
pub(crate) use resolve::resolve_pack;
pub(crate) use table::{Pack, PackRow, PACK_TABLE};
