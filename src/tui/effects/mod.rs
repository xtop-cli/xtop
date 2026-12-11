//! Frame-effect host driven by installed effect addons.
//!
//! Effects transform the fully rendered frame buffer after layout and before
//! the terminal flush. The kernel hosts at most one active effect, named by
//! the optional persisted `effect` config key. Effects are runtime addons: an
//! installed process addon receives the rendered frame and returns an
//! `EffectPatch` that is applied directly to the ratatui buffer.

mod host;

pub use host::EffectHost;
