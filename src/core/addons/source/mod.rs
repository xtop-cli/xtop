//! Source addon resolution: local directories and shallow git clones.

mod build;
mod from_source;
mod root;
mod wasm;

pub(super) use from_source::from_source;
pub(super) use root::root;

#[cfg(test)]
mod tests;
