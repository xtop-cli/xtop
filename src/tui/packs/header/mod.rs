//! Header widget: color-coded summary line with host and key metrics (UX7).
//!
//! Segments are painted with their role colors and dim `│` separators: host
//! (bold fg), theme (accent), layout (series-ramp slot 9), uptime (fg) and
//! load averages colored through the gauge ramp against the share of the
//! host's logical cores (good below 50% of the cores, warn from 50%, alert
//! at the cpu alert threshold). One long line when the area is at least 80
//! columns wide, two short lines otherwise.

mod lines;
mod render;
mod spans;

pub use render::render;

#[cfg(test)]
mod tests;
