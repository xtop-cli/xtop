//! Layout model for xtop: tree of areas that describes where widgets are
//! rendered inside the terminal.
//!
//! The model is UI-framework agnostic (no ratatui): the kernel translates it
//! to concrete constraints at render time.

mod deserialize;
mod parse;
mod serialize;
mod tree;

#[cfg(test)]
mod tests;

pub use tree::{Direction, LayoutArea, LayoutConstraint, LayoutDef, LayoutNode};
