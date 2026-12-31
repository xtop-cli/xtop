//! JSON encoding for one `xtop status` snapshot.

mod cpu;
mod devices;
mod memory;
mod network;
mod storage;
mod swap;
mod value;

pub(crate) use value::status_value;
