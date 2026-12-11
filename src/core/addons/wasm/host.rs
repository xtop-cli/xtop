//! Discovery and the plugin adapter for the external WASM widget helper.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use super::client::{self, Session};
use super::contract;
use super::replay::{replay, state_from_context};
use crate::core::plugin_contract::{
    Plugin, PluginCapability, PluginContext, PluginError, PluginManifest, PluginWidget,
};

/// Create a fresh host session for one module path.
pub(crate) type Launcher = Arc<dyn Fn(&Path) -> Result<Box<dyn Session>, String> + Send + Sync>;

/// Load one `.wasm` widget module as a plugin.
///
/// This is the single-module entrypoint used by addon widget installs; it
/// shares the exact same external-host path as [`discover`].
pub(crate) fn load_wasm(path: &Path) -> Result<Box<dyn Plugin>, String> {
    WasmWidgetPlugin::load(path).map(|plugin| Box::new(plugin) as Box<dyn Plugin>)
}

/// Whether the external helper binary is available.
pub(crate) fn host_available() -> bool {
    client::host_available()
}

/// Discover `.wasm` widgets in `dir`, one plugin per module.
///
/// A missing directory yields an empty list (running without runtime widgets
/// is the normal state). Without an external helper every module is skipped
/// after one diagnostic. Load errors are reported to stderr and skipped;
/// duplicate widget names keep the first file (sorted order) and warn.
pub(crate) fn discover(dir: &Path) -> Vec<Box<dyn Plugin>> {
    let mut plugins: Vec<Box<dyn Plugin>> = Vec::new();
    let mut names: HashSet<String> = HashSet::new();

    let Ok(entries) = std::fs::read_dir(dir) else {
        return plugins;
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("wasm"))
        .collect();
    paths.sort();
    if paths.is_empty() || !host_available() {
        return plugins;
    }

    for path in paths {
        match load_wasm(&path) {
            Ok(plugin) => {
                let name = plugin.manifest().id;
                if !names.insert(name.clone()) {
                    eprintln!(
                        "[xtop] wasm widget '{}' in {} ignored: name already loaded",
                        name,
                        path.display()
                    );
                    continue;
                }
                plugins.push(plugin);
            }
            Err(error) => {
                eprintln!(
                    "[xtop] wasm widget {} failed to load: {error}",
                    path.display()
                );
            }
        }
    }
    plugins
}

/// One loaded WASM widget.
pub(crate) struct WasmWidgetPlugin {
    path: PathBuf,
    pub(crate) manifest: PluginManifest,
    session: Box<dyn Session>,
    launcher: Launcher,
    pub(crate) max_processes: usize,
    tick: u64,
    /// Last widget-area size, updated by the render closure.
    size: Arc<Mutex<(u16, u16)>>,
    /// Last good draw list, replayed by the render closure.
    cache: Arc<Mutex<contract::DrawList>>,
    /// File mtime at load, for hot reload.
    mtime: Option<SystemTime>,
    /// Last tick error, to log once per distinct failure.
    last_error: Option<String>,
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

impl WasmWidgetPlugin {
    pub(crate) fn load(path: &Path) -> Result<Self, String> {
        let launcher: Launcher = Arc::new(|module| {
            client::ProcessHost::spawn(module).map(|host| Box::new(host) as Box<dyn Session>)
        });
        Self::load_with(path, launcher)
    }

    /// Build a plugin from a caller-supplied session factory.
    ///
    /// The first session is consumed for the initial manifest; later sessions
    /// are requested only for hot reloads.
    pub(crate) fn load_with(path: &Path, launcher: Launcher) -> Result<Self, String> {
        let mut session = launcher(path)?;
        let manifest = session.manifest()?;

        let fallback_name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("wasm-widget")
            .to_string();
        let name = if manifest.name.trim().is_empty() {
            fallback_name
        } else {
            manifest.name.trim().to_string()
        };
        if !manifest.api.is_empty() && manifest.api != contract::ABI_VERSION {
            eprintln!(
                "[xtop] wasm widget '{name}' targets contract {} (host speaks {}); loading anyway",
                manifest.api,
                contract::ABI_VERSION
            );
        }
        let max_processes = manifest.max_processes.clamp(1, 4096);
        let mtime = std::fs::metadata(path)
            .ok()
            .and_then(|meta| meta.modified().ok());

        Ok(Self {
            path: path.to_path_buf(),
            manifest: PluginManifest {
                id: name.clone(),
                name,
                version: manifest.version,
                description: manifest.description,
                capabilities: vec![
                    PluginCapability::ReadSystemInfo,
                    PluginCapability::RenderWidgets,
                ],
            },
            session,
            launcher,
            max_processes,
            tick: 0,
            size: Arc::new(Mutex::new((0, 0))),
            cache: Arc::new(Mutex::new(contract::DrawList::default())),
            mtime,
            last_error: None,
        })
    }

    /// Start a new host when the file changed. The new host must answer its
    /// manifest before it replaces the running one; failures keep the
    /// previous session and are logged once.
    fn reload_if_changed(&mut self) {
        let Some(mtime) = std::fs::metadata(&self.path)
            .ok()
            .and_then(|meta| meta.modified().ok())
        else {
            return;
        };
        if Some(mtime) == self.mtime {
            return;
        }
        self.mtime = Some(mtime);

        let mut session = match (self.launcher.as_ref())(&self.path) {
            Ok(session) => session,
            Err(error) => {
                self.report(format!("reload failed, keeping previous module: {error}"));
                return;
            }
        };
        let manifest = match session.manifest() {
            Ok(manifest) => manifest,
            Err(error) => {
                session.shutdown();
                self.report(format!("reload manifest error: {error}"));
                return;
            }
        };
        if !manifest.name.trim().is_empty() && manifest.name.trim() != self.manifest.id {
            eprintln!(
                "[xtop] wasm widget '{}' reloaded as '{}' (layout references keep using the original name)",
                self.manifest.id,
                manifest.name.trim()
            );
        }
        self.max_processes = manifest.max_processes.clamp(1, 4096);
        self.session.shutdown();
        self.session = session;
        self.last_error = None;
        eprintln!("[xtop] wasm widget '{}' reloaded", self.manifest.id);
    }

    /// Log a tick/reload failure once per distinct message.
    fn report(&mut self, error: String) {
        if self.last_error.as_deref() != Some(error.as_str()) {
            eprintln!("[wasm:{}] {error}", self.manifest.id);
            self.last_error = Some(error);
        }
    }

    pub(crate) fn tick_guest(&mut self, ctx: &PluginContext) {
        let (width, height) = self.size.lock().map(|size| *size).unwrap_or((0, 0));
        let state = match state_from_context(ctx, self.tick, width, height, self.max_processes) {
            Ok(state) => state,
            Err(error) => {
                self.report(format!("state build error: {error}"));
                return;
            }
        };
        match self.session.render(&state) {
            Ok(list) => {
                if let Ok(mut cache) = self.cache.lock() {
                    *cache = list;
                }
                self.last_error = None;
            }
            Err(error) => self.report(error),
        }
        self.tick += 1;
    }
}

impl Drop for WasmWidgetPlugin {
    fn drop(&mut self) {
        self.session.shutdown();
    }
}

impl Plugin for WasmWidgetPlugin {
    fn manifest(&self) -> PluginManifest {
        self.manifest.clone()
    }

    fn on_tick(&mut self, ctx: &mut PluginContext) -> Result<(), PluginError> {
        self.reload_if_changed();
        self.tick_guest(ctx);
        Ok(())
    }

    fn widget(&self) -> Option<PluginWidget> {
        let cache = self.cache.clone();
        let size = self.size.clone();
        Some(PluginWidget {
            name: self.manifest.id.clone(),
            render: Arc::new(move |frame, _state, area| {
                if let Ok(mut current) = size.lock() {
                    *current = (area.width, area.height);
                }
                if let Ok(list) = cache.lock() {
                    replay(frame, area, &list);
                }
            }),
        })
    }

    fn execute(
        &mut self,
        _ctx: &mut PluginContext,
        action: &str,
        _params: &str,
    ) -> Result<String, PluginError> {
        match action {
            "status" => {
                let ops = self.cache.lock().map(|list| list.ops.len()).unwrap_or(0);
                let last_error = self.last_error.clone();
                Ok(serde_json::json!({
                    "name": self.manifest.id,
                    "version": self.manifest.version,
                    "path": self.path.display().to_string(),
                    "ticks": self.tick,
                    "ops": ops,
                    "last_error": last_error,
                })
                .to_string())
            }
            "render" => {
                let list = self
                    .cache
                    .lock()
                    .map_err(|_| PluginError::Recoverable("draw cache poisoned".to_string()))?;
                serde_json::to_string(&*list)
                    .map_err(|error| PluginError::Recoverable(format!("encode error: {error}")))
            }
            "reload" => {
                self.mtime = None;
                self.reload_if_changed();
                Ok(r#"{"reload":"requested"}"#.to_string())
            }
            other => Err(PluginError::UnknownAction(other.to_string())),
        }
    }
}
