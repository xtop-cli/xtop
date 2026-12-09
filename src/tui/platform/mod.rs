//! Platform-specific terminal backends.
//!
//! Everything OS-specific lives under this tree: `unix` (Linux, macOS and
//! other POSIX systems), `windows` and the fallback. The facade in
//! [`crate::tui::terminal`] stays free of `cfg` attributes.

#[cfg(not(any(unix, windows)))]
mod fallback;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(not(any(unix, windows)))]
pub(crate) use fallback::{init, install_panic_hook, restore};
#[cfg(unix)]
pub(crate) use unix::{init, install_panic_hook, restore};
#[cfg(windows)]
pub(crate) use windows::{init, install_panic_hook, restore};
