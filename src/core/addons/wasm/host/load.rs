use std::path::Path;
use std::sync::{Arc, Mutex};

use super::super::client::{self, Session};
use super::super::contract;
use super::WasmWidgetPlugin;
use crate::core::plugins::runtime::{PluginCapability, PluginManifest};

/// Session factory used to start and reload one widget module.
pub(crate) type Launcher = Arc<dyn Fn(&Path) -> Result<Box<dyn Session>, String> + Send + Sync>;

impl WasmWidgetPlugin {
    pub(crate) fn load(path: &Path) -> Result<Self, String> {
        let launcher: Launcher = Arc::new(|module| {
            client::connect(module).map(|host| Box::new(host) as Box<dyn Session>)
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
}
