//! Convert ratatui buffers to effect frames and apply effect patches.

mod color;
mod convert;
mod modifier;
mod patch;

pub(crate) use convert::to_frame;
pub(crate) use patch::apply_patch;

#[cfg(test)]
#[path = "../frame_tests.rs"]
mod tests;
