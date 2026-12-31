//! Offscreen test double for `WidgetState` plus the render helpers the
//! widget crates' `#[cfg(test)]` modules share.
//!
//! Gated behind the `testkit` cargo feature; every widget crate enables it
//! in its `[dev-dependencies]` (`xtop-widget-core = { features =
//! ["testkit"] }`), so the double is only compiled for tests and never leaks
//! into a consumer build.
//!
//! [`TinyState`] is the minimal truthful double: `empty()` is a neutral
//! snapshot with empty histories plus the per-widget glyph defaults;
//! `sampled()` adds a little data so the chart paths run too. Tests can add
//! fabricated per-core/per-iface/per-disk data, uid mappings, per-process
//! cpu histories and a `widget_options()` object — the knobs the layout
//! options switch on. The palette is per-slot distinct RGB
//! (`[i*16; 3]` per slot, slot 0 = black, slot 15 = white-ish) so style
//! spot checks can tell roles apart via [`slot_color`].

mod constructors;
mod fixtures;
mod processes;
mod sampled;
mod state;
mod terminal;

pub use constructors::*;
pub use fixtures::TinyState;
pub use processes::process;
pub use terminal::*;
