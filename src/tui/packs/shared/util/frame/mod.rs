//! Widget frame prologue, glyph option resolution and chart x bounds.

mod bounds;
mod options;
mod prologue;

pub use bounds::x_bounds;
pub use options::{resolved_borders, resolved_charset};
#[allow(unused_imports)]
pub use options::{OPT_BORDERS, OPT_CHARSET};
pub use prologue::draw_frame;
