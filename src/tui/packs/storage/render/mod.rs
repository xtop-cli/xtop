//! Storage widget entry point and row composition.

mod compact;
mod entry;
mod free_share;
mod layout;
mod wide;

pub use entry::render;
pub(crate) use layout::PCT_WIDTH;
