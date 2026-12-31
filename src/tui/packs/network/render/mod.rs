//! Network widget entry point and chart composition.

mod entry;
mod history;
mod layout;

pub use entry::render;
pub(crate) use layout::{BAR_MIN_WIDTH, BAR_WIDTH, NAME_WIDTH, ROWS_MIN_WIDTH, TOT_MIN_WIDTH};
