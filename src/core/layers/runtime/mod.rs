//! Runtime hosts for layers: native persistent process, WASM via provider
//! bridge, and the JSON-line process transport.

pub(super) mod line;
mod native;
mod provider;
mod session;
mod wasm;

pub(crate) use provider::{provider_available, ProviderClient as ProviderBridge};
pub(crate) use session::{LayerSession, RenderInput};
