//! Local manifest of downloaded assets.
//!
//! The catalog is the remote source of truth; this file records what has been
//! installed locally so `theme list` and `layout list` can show version,
//! author and license without network access.

mod entries;
mod model;
mod storage;

pub use entries::{find_by_name, get, record};
pub use model::{InstalledAsset, InstalledManifest, MANIFEST_SCHEMA};
pub use storage::{installed_manifest_path, load};
