//! External-process wire protocol: one JSON object per line.

use serde::{Deserialize, Serialize};

use super::{Manifest, Op, State};

/// Host to guest request (one JSON object per line).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    /// Ask for the guest manifest; sent once at load.
    Manifest,
    /// Ask for a draw list for the given state; sent once per tick.
    Render { state: Box<State> },
    /// Ask the guest to exit cleanly; sent on shutdown.
    Shutdown,
}

/// Guest to host response (one JSON object per line).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    Manifest {
        manifest: Manifest,
    },
    Draw {
        ops: Vec<Op>,
    },
    /// Free-form diagnostic line; the host prints it to stderr.
    Log {
        message: String,
    },
}
