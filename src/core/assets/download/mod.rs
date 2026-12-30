//! Fetch the official catalog and install themes or layouts.
//!
//! Network access is delegated to `curl` (present on Linux, macOS and modern
//! Windows); local paths and `file://` URLs are accepted for development and
//! tests. Downloads are verified against the catalog SHA-256 before the file
//! is moved into the user config directory.

mod atomic;
mod install;
mod report;
mod selection;
mod source;

pub use report::{Outcome, Report};
pub use selection::{download_config, download_kind};
pub(crate) use source::fetch_url;
pub use source::{catalog_url, fetch_catalog, DEFAULT_CATALOG_URL};
