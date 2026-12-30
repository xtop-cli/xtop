//! Fetching the latest release tag from GitHub.

use std::process::Command;

use serde_json::Value;

use super::ReleaseError;

const RELEASE_API: &str = "https://api.github.com/repos/xtop-cli/xtop/releases/latest";

/// Fetch the latest published version, or `None` when the release API
/// reports 404. The HTTP status is classified by curl's `%{http_code}`
/// output rather than by matching error message text.
pub(crate) fn latest_version() -> anyhow::Result<Option<String>> {
    match fetch_latest_release() {
        Ok(version) => Ok(Some(version)),
        Err(ReleaseError::NotFound) => Ok(None),
        Err(ReleaseError::Unavailable(error)) => Err(error),
    }
}

fn fetch_latest_release() -> Result<String, ReleaseError> {
    let output = Command::new("curl")
        .args([
            "-sS",
            "-L",
            "--max-time",
            "60",
            "-w",
            "\n%{http_code}",
            "-H",
            "User-Agent: xtop",
            RELEASE_API,
        ])
        .output()
        .map_err(|error| {
            ReleaseError::Unavailable(anyhow::anyhow!(
                "failed to run curl ({error}); install curl to check for updates"
            ))
        })?;
    let (body, code) = split_http_code(&output.stdout).ok_or_else(|| {
        ReleaseError::Unavailable(anyhow::anyhow!(
            "curl returned an unreadable release response"
        ))
    })?;
    if code == "404" {
        return Err(ReleaseError::NotFound);
    }
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(ReleaseError::Unavailable(anyhow::anyhow!(
            "curl failed for {RELEASE_API}: {}",
            message.trim()
        )));
    }
    if let Some(error) = classify_http_status(code) {
        return Err(error);
    }
    let value: Value = serde_json::from_slice(body).map_err(|error| {
        ReleaseError::Unavailable(anyhow::anyhow!("invalid GitHub release response: {error}"))
    })?;
    let tag = value
        .get("tag_name")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            ReleaseError::Unavailable(anyhow::anyhow!("GitHub release response has no tag_name"))
        })?;
    Ok(tag.trim_start_matches('v').to_string())
}

pub(super) fn classify_http_status(code: &str) -> Option<ReleaseError> {
    match code {
        "200" => None,
        "404" => Some(ReleaseError::NotFound),
        _ => Some(ReleaseError::Unavailable(anyhow::anyhow!(
            "GitHub release API returned HTTP {code}"
        ))),
    }
}

pub(super) fn split_http_code(stdout: &[u8]) -> Option<(&[u8], &str)> {
    let position = stdout.iter().rposition(|byte| *byte == b'\n')?;
    let code = std::str::from_utf8(&stdout[position + 1..]).ok()?.trim();
    Some((&stdout[..position], code))
}
