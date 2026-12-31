//! Unified usage/temp/power row, history plot and the classic chart path.

mod average;
mod bar;
mod classic;
mod history;
mod legacy;
mod segment;
mod segments;

pub(crate) use average::average_history;
pub(crate) use bar::unified_bar_row;
pub(crate) use history::draw_history_area;
