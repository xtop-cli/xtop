//! Non-Unix CLI platform hooks.

pub(crate) fn reset_sigpipe() {}

/// Non-Unix: treat regular files as executable candidates.
pub(crate) fn is_executable(metadata: &std::fs::Metadata) -> bool {
    metadata.is_file()
}
