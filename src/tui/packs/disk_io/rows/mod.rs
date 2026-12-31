//! Per-device read/write rows.

mod compact;
mod device;
mod wide;

pub(crate) use device::device_row;
