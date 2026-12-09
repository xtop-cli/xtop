//! Unix CLI platform hooks.

/// Restore the default SIGPIPE behavior so pipelines like
/// `xtop status | head` exit quietly instead of panicking on a closed
/// stdout.
pub(crate) fn reset_sigpipe() {
    // SAFETY: signal has no preconditions beyond a valid signal number and
    // handler; SIG_DFL is the default disposition.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}
