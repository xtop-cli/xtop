//! Composite data provider: kernel provider plus plugin providers.
mod provider;
mod trait_impl;

#[cfg(test)]
mod tests;

pub use provider::CompositeProvider;
