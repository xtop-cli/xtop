use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Unique temporary path under `parent` (kept short and safe).
pub(crate) fn temp_path(label: &str, parent: &std::path::Path) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    parent.join(format!(".{label}-{}-{stamp}", std::process::id()))
}
