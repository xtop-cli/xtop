//! Load-history chart, inline sparkline and the classic chart fallback.

mod legacy;
mod load;
mod spark;

pub(crate) use load::draw_load_chart;
pub(crate) use spark::sparkline;
