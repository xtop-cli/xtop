//! Disk I/O widget entry point and chart composition.

mod devices;
mod entry;
mod history;
mod layout;

pub use entry::render;
pub(crate) use layout::{BAR_WIDTH_MIN, COMPACT_MAX};
