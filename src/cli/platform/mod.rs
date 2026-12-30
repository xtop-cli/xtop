//! Small platform shims for the CLI: signal handling and path helpers.
//!
//! Everything OS-specific in the CLI surface lives here so the command
//! modules stay `cfg`-free.

#[cfg(not(unix))]
mod fallback;
#[cfg(unix)]
mod unix;

#[cfg(not(unix))]
pub(crate) use fallback::{is_executable, reset_sigpipe};
#[cfg(unix)]
pub(crate) use unix::{is_executable, reset_sigpipe};

mod paths;
pub(crate) use paths::home_dir;
