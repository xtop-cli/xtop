//! Official asset catalog schema and lookup.
//!
//! `catalog.json` lives in the `xtop-cli/themes` repository and lists the
//! downloadable themes and layouts with their version, author, license, file
//! name, raw URL and SHA-256. The kernel keeps only the base `x` theme seed
//! and native `Base` layout embedded.

mod lookup;
mod model;
mod parse;
#[cfg(test)]
mod tests;
mod validation;

pub use model::{Asset, AssetKind, Catalog, CatalogBase};
