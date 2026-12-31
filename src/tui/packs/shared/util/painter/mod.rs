//! Single-cell text helpers and the direct-buffer painter.

mod bar;
mod buffer;
mod text;

pub use bar::block_bar;
pub use buffer::Painter;
pub use text::{sanitize_text, truncate_chars};
