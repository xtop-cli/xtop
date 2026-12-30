//! Installation-medium detection for `xtop update`.

mod detect;
mod model;
mod resolve;

pub(super) use model::Medium;
pub(super) use resolve::{current_executable, resolve_medium};
