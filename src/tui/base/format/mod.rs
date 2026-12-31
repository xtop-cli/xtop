//! Shared rows and formatting for the native `base` widget.

mod bytes;
mod memory;
mod process;
mod sparkline;

pub(super) use bytes::{format_uptime, human, rate};
pub(super) use memory::memory_line;
pub(super) use process::{average_usage, process_lines};
pub(super) use sparkline::spark;
