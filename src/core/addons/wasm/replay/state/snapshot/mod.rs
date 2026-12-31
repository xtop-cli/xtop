//! Kernel snapshot → contract snapshot conversion.

mod convert;
mod devices;
mod networking;
mod processes;
mod resources;
mod storage;
mod system_info;

pub use convert::snapshot_to_contract;
