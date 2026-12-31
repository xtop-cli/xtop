//! Layer session: one live layer process (native or provider-backed WASM).

mod ops;
mod validate;

use std::time::Duration;
use xtop_addon_api::model::SystemSnapshot;
use xtop_layer_api::{LayerLimits, LayerOperation, LayerRuntime, LayerState};

use super::native::NativeLayer;
use super::wasm::WasmLayer;
use crate::core::layers::manifest::InstalledLayer;
use crate::core::theme::Theme;

/// Inputs for one `render` operation.
pub(crate) struct RenderInput<'a> {
    pub snapshot: &'a SystemSnapshot,
    pub state: LayerState,
    pub size: (u16, u16),
    pub config: serde_json::Value,
    pub tick: u64,
    pub theme: &'a Theme,
}

pub(super) fn timeout_for(limits: &LayerLimits, operation: LayerOperation) -> Duration {
    let ms = match operation {
        LayerOperation::Render => limits.render_timeout_ms,
        LayerOperation::Describe => limits.describe_timeout_ms,
        LayerOperation::Command | LayerOperation::Shutdown => limits.command_timeout_ms,
    };
    Duration::from_millis(ms.max(1))
}

pub(super) enum Backend {
    Native(NativeLayer),
    Wasm(Box<WasmLayer>),
}

/// A connected layer session bound to one installed layer.
pub(crate) struct LayerSession {
    pub(super) installed: InstalledLayer,
    pub(super) backend: Backend,
    pub(super) next_id: u64,
}

impl LayerSession {
    /// Connect to an installed layer, enforcing the runtime provider rule.
    pub(crate) fn connect(installed: &InstalledLayer) -> Result<Self, String> {
        let backend = match installed.manifest.runtime {
            LayerRuntime::Native => Backend::Native(NativeLayer::new(installed)),
            LayerRuntime::Wasm => Backend::Wasm(Box::new(WasmLayer::new(installed)?)),
        };
        Ok(Self {
            installed: installed.clone(),
            backend,
            next_id: 0,
        })
    }

    /// Stop the layer process cleanly and release resources.
    pub(crate) fn shutdown(&mut self) {
        let _ = self.send(xtop_layer_api::LayerRequest::shutdown(
            self.installed.manifest.name.clone(),
        ));
        match &mut self.backend {
            Backend::Native(layer) => layer.kill(),
            Backend::Wasm(layer) => layer.kill(),
        }
    }
}
