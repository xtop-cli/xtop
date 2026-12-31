//! Platform-specific update execution: installer choice and elevation.
//!
//! The CLI never writes a downloaded installer to a predictable temp path.
//! The platform module streams the bytes into the interpreter's standard
//! input instead (`bash -s -- ...`, or a PowerShell `-Command -` envelope on
//! Windows), so a local attacker cannot win a `tmp` race against the updater.

/// The installer dialect for the current platform.
pub(super) struct Installer {
    /// Official prebuilt installer URL.
    pub(super) url: &'static str,
    /// Interpreter that consumes the script from standard input.
    pub(super) program: &'static str,
    /// Flag that pins a release version.
    pub(super) version_flag: &'static str,
}

#[cfg(not(any(unix, windows)))]
mod fallback;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(not(any(unix, windows)))]
pub(super) use fallback::{installer, run_command, run_installer};
#[cfg(unix)]
pub(super) use unix::{installer, run_command, run_installer};
#[cfg(windows)]
pub(super) use windows::{installer, run_command, run_installer};
