//! WASM widget sessions routed through the installed runtime provider.
//!
//! The kernel no longer spawns `xtop-wasm-host`; an installed provider layer
//! (`provides: ["wasm"]`) owns the WASM engine and executes guest modules.
//! Without a provider, loading fails with the install hint for the `wasm`
//! layer.

mod provider_session;

use std::path::Path;

pub(crate) use provider_session::ProviderSession;

/// A host session the widget adapter can drive.
pub(crate) trait Session: Send {
    /// Ask the guest for its manifest.
    fn manifest(&mut self) -> Result<xtop_addon_api::widget::Manifest, String>;

    /// Ask the guest to render one state.
    fn render(
        &mut self,
        state: &xtop_addon_api::widget::State,
    ) -> Result<xtop_addon_api::widget::DrawList, String>;

    /// Ask the guest to exit and release provider resources.
    fn shutdown(&mut self);
}

/// Connect a provider-backed session for one widget module.
pub(crate) fn connect(path: &Path) -> Result<ProviderSession, String> {
    ProviderSession::connect(path)
}

/// Whether an installed runtime provider for WASM is available.
pub(crate) fn available() -> bool {
    crate::core::layers::provider_available("wasm")
}
