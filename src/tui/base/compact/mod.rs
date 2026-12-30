//! Compact view (40x8 floor): one clipped line per section.

mod cpu;
mod disk;
mod network;
mod render;

pub(super) use render::render_compact;
