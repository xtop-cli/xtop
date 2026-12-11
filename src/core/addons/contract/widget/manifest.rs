use serde::{Deserialize, Serialize};

use super::ABI_VERSION;

/// Guest widget metadata returned by `manifest()`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    /// Widget name as layouts reference it.
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    /// Upper bound on processes included in each state snapshot.
    #[serde(default = "default_max_processes")]
    pub max_processes: usize,
    /// Contract version the guest was written against.
    #[serde(default)]
    pub api: String,
}

fn default_max_processes() -> usize {
    50
}

impl Default for Manifest {
    fn default() -> Self {
        Self {
            name: String::new(),
            version: String::new(),
            description: String::new(),
            author: String::new(),
            max_processes: default_max_processes(),
            api: ABI_VERSION.to_string(),
        }
    }
}
