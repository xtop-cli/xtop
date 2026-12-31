//! Kernel `SystemDetails` → contract details conversion.

mod convert;
mod disks;
mod memory;
mod networking;
mod processes;

pub(super) use convert::details_to_contract;
