//! Human-readable `xtop status` rendering, split by section group.

mod cpu;
mod devices;
mod host;
mod memory;
mod network;
mod sections;
mod storage;
mod summary;

pub(crate) use sections::print_status_section;
pub(crate) use summary::print_status;
