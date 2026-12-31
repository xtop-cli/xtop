//! Release lookup and version comparison for `xtop update --check`.

mod compare;
mod error;
mod fetch;

#[cfg(test)]
mod tests;

pub(super) use compare::is_newer;
pub(super) use error::ReleaseError;
pub(super) use fetch::latest_version;
