//! Windows update execution.
//!
//! There is no `sudo` on Windows: elevation is inherited from the terminal.
//! If the target directory is not writable, the updater asks the user to
//! re-run from an elevated shell instead of silently spawning something.
//! The installer is streamed into `powershell -Command -`; it is never
//! written to a temp file.

mod command;
mod elevation;
mod envelope;
mod installer;
mod stream;

pub(crate) use command::run_command;
pub(crate) use installer::installer;
pub(crate) use stream::run_installer;
