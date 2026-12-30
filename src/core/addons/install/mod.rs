//! Install source and precompiled addons into the config addon roots.

mod binary;
mod local;
mod remove;
mod report;
mod stage;
mod temp;

pub(crate) use binary::install_binary;
pub(crate) use local::install_source;
pub(crate) use remove::{remove, remove_kind};
pub(crate) use report::{InstallReport, RemovedAddon};
pub(super) use stage::{ensure_kind, stage};
pub(super) use temp::temp_path;
