use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use super::super::client::Session;
use super::super::contract;
use super::load::Launcher;
use crate::core::plugins::runtime::PluginManifest;

/// One loaded WASM widget.
pub(crate) struct WasmWidgetPlugin {
    pub(super) path: PathBuf,
    pub(crate) manifest: PluginManifest,
    pub(super) session: Box<dyn Session>,
    pub(super) launcher: Launcher,
    pub(crate) max_processes: usize,
    pub(super) tick: u64,
    /// Last widget-area size, updated by the render closure.
    pub(super) size: Arc<Mutex<(u16, u16)>>,
    /// Last good draw list, replayed by the render closure.
    pub(super) cache: Arc<Mutex<contract::DrawList>>,
    /// File mtime at load, for hot reload.
    pub(super) mtime: Option<SystemTime>,
    /// Last tick error, to log once per distinct failure.
    pub(super) last_error: Option<String>,
}

impl std::fmt::Debug for WasmWidgetPlugin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WasmWidgetPlugin")
            .field("path", &self.path)
            .field("name", &self.manifest.id)
            .field("max_processes", &self.max_processes)
            .finish()
    }
}
