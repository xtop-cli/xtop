//! Shared parsing and execution for `xtop addon install` and the typed
//! `xtop <kind> install` groups.
//!
//! Both forms accept the same `--source` / `--binary` options. The typed
//! groups also accept a bare path or URL as a shortcut for `--source`, and
//! pass the expected [`xtop_addon_api::AddonKind`] through so
//! a mismatched manifest fails before anything is built, downloaded or staged.

mod parse;
mod request;
mod run;

pub(crate) use parse::parse;
pub(crate) use request::wants_flag_install;
pub(crate) use run::{cmd_addon, run};
