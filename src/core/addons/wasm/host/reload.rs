use super::widget::WasmWidgetPlugin;

impl WasmWidgetPlugin {
    /// Start a new host when the file changed. The new host must answer its
    /// manifest before it replaces the running one; failures keep the
    /// previous session and are logged once.
    pub(super) fn reload_if_changed(&mut self) {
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
    pub(super) fn report(&mut self, error: String) {
        if self.last_error.as_deref() != Some(error.as_str()) {
            eprintln!("[wasm:{}] {error}", self.manifest.id);
            self.last_error = Some(error);
        }
    }
}
