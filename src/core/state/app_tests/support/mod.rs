//! Shared fixtures for the app-state scenario tests.

mod process;
mod snapshot;
mod state;

pub(super) use process::proc;
pub(super) use snapshot::snapshot_with;
pub(super) use state::{simple_layout, test_state};
