//! Non-unix executable handling: no permission bit to set or check.

use std::fs::Metadata;
use std::path::Path;

pub(crate) fn is_executable(_metadata: &Metadata) -> bool {
    true
}

pub(crate) fn ensure_executable(_path: &Path) -> std::io::Result<()> {
    Ok(())
}
