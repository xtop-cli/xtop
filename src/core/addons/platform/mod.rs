//! Platform helpers for addon executable permissions.

#[cfg(not(unix))]
mod fallback;
#[cfg(unix)]
mod unix;

#[cfg(not(unix))]
pub(crate) use fallback::{ensure_executable, is_executable};
#[cfg(unix)]
pub(crate) use unix::{ensure_executable, is_executable};

#[cfg(unix)]
#[cfg(test)]
#[path = "unix_tests.rs"]
mod unix_tests;
