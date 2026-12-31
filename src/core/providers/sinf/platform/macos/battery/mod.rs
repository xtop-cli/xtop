//! macOS battery probe from `/usr/bin/pmset -g batt`.
//!
//! `pmset` is present on every macOS install and returns instantly (it reads
//! the IOKit power source state). Running it per refresh keeps this probe
//! dependency-free; the parser below is pure and unit-tested.

mod parse;
mod probe;

#[cfg(test)]
mod tests;

pub use probe::read_batteries;
