//! Typed release lookup errors.

/// Why the latest release could not be resolved.
#[derive(Debug)]
pub(crate) enum ReleaseError {
    /// GitHub answered 404: the repository has no published release yet.
    NotFound,
    /// Everything else: network, HTTP, or malformed response.
    Unavailable(anyhow::Error),
}

impl std::fmt::Display for ReleaseError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(formatter, "no published release found"),
            Self::Unavailable(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for ReleaseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NotFound => None,
            Self::Unavailable(error) => error.source(),
        }
    }
}
