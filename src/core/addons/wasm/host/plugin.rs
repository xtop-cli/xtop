use std::sync::Arc;

use super::super::replay::{replay, state_from_context};
use super::widget::WasmWidgetPlugin;
use crate::core::plugins::runtime::{
    Plugin, PluginContext, PluginError, PluginManifest, PluginWidget,
};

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

impl WasmWidgetPlugin {
    pub(crate) fn tick_guest(&mut self, ctx: &PluginContext) {
        let (width, height) = self.size.lock().map(|size| *size).unwrap_or((0, 0));
        let state = match state_from_context(ctx, self.tick, width, height, self.max_processes) {
            Ok(state) => state,
            Err(error) => return self.report(format!("state build error: {error}")),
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
