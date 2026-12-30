//! The per-core grid rows (labels, percent, frequency, heat mark, bar,
//! temperature).

mod extras;
mod fit;
mod grid;

pub(crate) use fit::fit_extras;
pub(crate) use grid::draw_grid;
