//! Optional action metadata read from an installed addon manifest.
//!
//! The [`AddonManifest`](xtop_addon_api::AddonManifest) contract does not carry
//! actions, so the kernel reads the extra `actions` key from the manifest
//! JSON itself. Unknown keys are ignored by the API, which keeps published
//! addons compatible.

mod actions;
mod model;
mod parse;

pub(crate) use actions::actions;
#[allow(unused_imports)]
pub(crate) use model::AddonAction;
