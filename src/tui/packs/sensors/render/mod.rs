//! Sensors widget entry point and temperature grid.

mod cells;
mod entry;
mod grid;
mod layout;
mod title;

pub use entry::render;
pub(crate) use layout::CHART_MIN_WIDTH;
