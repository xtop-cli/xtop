use std::fs;
use std::path::Path;

pub(super) fn write_atomic(dest: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    let parent = dest
        .parent()
        .ok_or_else(|| anyhow::anyhow!("invalid destination {}", dest.display()))?;
    fs::create_dir_all(parent)
        .map_err(|error| anyhow::anyhow!("failed to create {}: {error}", parent.display()))?;
    let file_name = dest
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| anyhow::anyhow!("invalid destination {}", dest.display()))?;
    let tmp = parent.join(format!(".{file_name}.tmp-{}", std::process::id()));
    fs::write(&tmp, bytes)
        .map_err(|error| anyhow::anyhow!("failed to write {}: {error}", tmp.display()))?;
    if dest.exists() {
        fs::remove_file(dest)
            .map_err(|error| anyhow::anyhow!("failed to replace {}: {error}", dest.display()))?;
    }
    fs::rename(&tmp, dest)
        .map_err(|error| anyhow::anyhow!("failed to move {}: {error}", dest.display()))?;
    Ok(())
}
