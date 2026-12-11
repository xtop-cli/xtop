use serde::{Deserialize, Serialize};

/// Runtime protocol used between the host and an addon.
///
/// Wire values: `process_json_v1`, `data_v1`, `wasm_v1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddonProtocol {
    /// Line-delimited JSON over the addon process's stdin/stdout.
    ProcessJsonV1,
    /// Static data files read by the host; no entrypoint.
    DataV1,
    /// WebAssembly module loaded by the host (future path).
    WasmV1,
}

impl AddonProtocol {
    /// Wire value of this protocol.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ProcessJsonV1 => "process_json_v1",
            Self::DataV1 => "data_v1",
            Self::WasmV1 => "wasm_v1",
        }
    }
}
