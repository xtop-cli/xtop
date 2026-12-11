//! Kernel-local addon contract: manifests, kinds, protocols, effects and the
//! runtime widget wire types.
//!
//! This module is the internalized copy of the former `xtop-addon-api` crate.
//! The serde/wire shapes are unchanged so installed addons and guests keep
//! working; the kernel simply no longer links the contract crate.
//!
//! The full guest-facing surface is preserved even where the kernel does not
//! call every helper; the wire types are exercised by the tests below.

#![allow(dead_code)]

mod effect;
mod kind;
mod manifest;
mod process;
mod protocol;

pub mod widget;

#[cfg(test)]
mod tests;

pub use effect::{EffectCell, EffectColor, EffectFrame, EffectPatch};
pub use kind::AddonKind;
pub use manifest::AddonManifest;
pub use process::{ProcessRequest, ProcessResponse};
pub use protocol::AddonProtocol;

/// Current addon manifest schema version.
pub const ADDON_SCHEMA: u32 = 1;

/// Kernel-local alias for [`ADDON_SCHEMA`].
pub const SCHEMA: u32 = ADDON_SCHEMA;
