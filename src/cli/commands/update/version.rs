//! Release lookup and version comparison for `xtop update --check`.

use std::process::Command;

use serde_json::Value;

const RELEASE_API: &str = "https://api.github.com/repos/xtop-cli/xtop/releases/latest";

/// Why the latest release could not be resolved.
#[derive(Debug)]
pub(super) enum ReleaseError {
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

/// Fetch the latest published version, or `None` when the release API
/// reports 404. The HTTP status is classified by curl's `%{http_code}`
/// output rather than by matching error message text.
pub(super) fn latest_version() -> anyhow::Result<Option<String>> {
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

fn classify_http_status(code: &str) -> Option<ReleaseError> {
    match code {
        "200" => None,
        "404" => Some(ReleaseError::NotFound),
        _ => Some(ReleaseError::Unavailable(anyhow::anyhow!(
            "GitHub release API returned HTTP {code}"
        ))),
    }
}

fn split_http_code(stdout: &[u8]) -> Option<(&[u8], &str)> {
    let position = stdout.iter().rposition(|byte| *byte == b'\n')?;
    let code = std::str::from_utf8(&stdout[position + 1..]).ok()?.trim();
    Some((&stdout[..position], code))
}

pub(super) fn is_newer(latest: &str, current: &str) -> bool {
    version_parts(latest) > version_parts(current)
}

fn version_parts(version: &str) -> Vec<u64> {
    version
        .trim_start_matches('v')
        .split(['-', '+'])
        .next()
        .unwrap_or(version)
        .split('.')
        .map(|part| part.parse::<u64>().unwrap_or(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{classify_http_status, split_http_code, ReleaseError};

    #[test]
    fn http_code_is_split_off_the_body() {
        let (body, code) = split_http_code(b"{\"ok\":true}\n200").expect("status");
        assert_eq!(body, b"{\"ok\":true}");
        assert_eq!(code, "200");
    }

    #[test]
    fn not_found_status_is_classified_typed() {
        let (_, code) = split_http_code(b"Not Found\n404").expect("status");
        assert_eq!(code, "404");
        assert!(matches!(
            classify_http_status(code),
            Some(ReleaseError::NotFound)
        ));
        assert!(classify_http_status("200").is_none());
    }
}
