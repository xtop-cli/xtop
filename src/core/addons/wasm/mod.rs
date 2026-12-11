//! Runtime widget host for sandboxed WASM addons (`wasm_v1`).
//!
//! Widget modules are installed as widget addons (`~/.config/xtop/widget/<id>/`)
//! and loaded one at a time with [`load_wasm`]. They register through the
//! normal plugin widget path, keep precedence over compiled-in packs and can
//! replace any widget name. [`discover`] keeps scanning bare `*.wasm` files in
//! the legacy `~/.config/xtop/wasm/` directory (overridable with
//! `XTOP_WASM_DIR`).
//!
//! # Lifecycle
//!
//! - **Load**: [`load_wasm`] or [`discover`] resolves the external
//!   `xtop-wasm-host` helper and starts one process per module. The helper
//!   owns the wasmi sandbox; the kernel only speaks JSON lines. A missing
//!   helper logs once and disables WASM widgets without failing the command.
//! - **Tick**: the host builds a [`contract::State`] from the plugin view,
//!   sends `render`, and caches the resulting draw list. A failed render keeps
//!   the last good draw list and logs once.
//! - **Render**: the cached draw list is replayed onto the frame. Render
//!   never talks to the helper, so a slow guest can never stall a frame.
//! - **Hot reload**: a changed file mtime starts a new helper and requests its
//!   manifest before replacing the running one; the last good draw list stays
//!   on screen if reload fails.
//! - **Shutdown**: the helper receives `shutdown` and is killed and reaped if
//!   it does not exit promptly.
//!
//! # Module layout
//!
//! [`host`] owns discovery and the plugin adapter, [`client`] wraps the
//! external process and wire transport, and [`replay`] turns draw lists into
//! ratatui widgets.

mod client;
mod host;
mod replay;

#[cfg(test)]
mod tests;

pub(crate) use crate::core::addons::contract::widget as contract;
pub(crate) use host::{discover, host_available, load_wasm};

/// Environment variable overriding the widget directory.
pub(crate) const DIR_ENV: &str = "XTOP_WASM_DIR";

/// The conventional directory name under the kernel config dir.
pub(crate) const DIR_NAME: &str = "wasm";
