use std::path::PathBuf;
use std::time::Duration;

use serde_json::Value;
use xtop_addon_api::widget::{DrawList, Manifest, Request, Response, State};
use xtop_layer_api::{GuestDescriptor, GuestKind};

use crate::core::layers::ProviderBridge;

use super::Session;

const MANIFEST_TIMEOUT: Duration = Duration::from_millis(5_000);
const RENDER_TIMEOUT: Duration = Duration::from_millis(500);
const SHUTDOWN_TIMEOUT: Duration = Duration::from_millis(500);

/// Widget guest session backed by the generic runtime-provider bridge.
pub(crate) struct ProviderSession {
    bridge: ProviderBridge,
    path: PathBuf,
}

impl ProviderSession {
    pub(crate) fn connect(path: &std::path::Path) -> Result<Self, String> {
        let bridge = ProviderBridge::connect("wasm")?;
        Ok(Self {
            bridge,
            path: path.to_path_buf(),
        })
    }

    fn guest(&self) -> GuestDescriptor {
        GuestDescriptor {
            kind: Some(GuestKind::Widget),
            runtime: "wasm".to_string(),
            path: self.path.display().to_string(),
            entry: None,
            manifest: None,
        }
    }

    fn request(&mut self, request: Request, timeout: Duration) -> Result<Response, String> {
        let params = serde_json::to_value(&request).map_err(|error| error.to_string())?;
        let value = self
            .bridge
            .execute(self.guest(), "request", params, timeout)?;
        serde_json::from_value(value)
            .map_err(|error| format!("invalid widget guest response: {error}"))
    }
}

impl Session for ProviderSession {
    fn manifest(&mut self) -> Result<Manifest, String> {
        match self.request(Request::Manifest, MANIFEST_TIMEOUT)? {
            Response::Manifest { manifest } => Ok(manifest),
            Response::Log { message } => Err(message),
            other => Err(format!("unexpected manifest response: {other:?}")),
        }
    }

    fn render(&mut self, state: &State) -> Result<DrawList, String> {
        let request = Request::Render {
            state: Box::new(state.clone()),
        };
        match self.request(request, RENDER_TIMEOUT)? {
            Response::Draw { ops } => Ok(DrawList { ops }),
            Response::Log { message } => Err(message),
            other => Err(format!("unexpected render response: {other:?}")),
        }
    }

    fn shutdown(&mut self) {
        let _ = self
            .bridge
            .execute(self.guest(), "shutdown", Value::Null, SHUTDOWN_TIMEOUT);
    }
}
