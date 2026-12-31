//! Summary widget entry point and content composition.

mod content;
mod entry;
mod layout;

pub use entry::render;
pub(crate) use layout::{CHART_MIN_WIDTH, PCT_WIDTH};
