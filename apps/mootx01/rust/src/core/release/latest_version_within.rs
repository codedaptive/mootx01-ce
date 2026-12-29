//! The latest release version, with an optional deadline.

use super::release_curl::release_curl;
use super::release_error::ReleaseError;
use super::repo::REPO;

/// `latest_version` with a hard cap on the whole transfer (curl
/// `--max-time`). The resident daemon's update advisory calls this from
/// inside a tool dispatch (behind the dispatcher mutex), so an
/// unreachable-but-not-refusing feed host must fail at the deadline
/// instead of holding tool dispatch for curl's own default (which can
/// run to minutes). `None` preserves the interactive `upgrade`
/// command's unbounded behavior unchanged.
pub fn latest_version_within(timeout_secs: Option<u64>) -> Result<String, ReleaseError> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let out = curl_stdout_within(&url, timeout_secs)?;
    let v: serde_json::Value = serde_json::from_slice(&out)
        .map_err(|e| ReleaseError::Network(format!("GitHub API returned non-JSON: {e}")))?;
    let tag = v
        .get("tag_name")
        .and_then(|t| t.as_str())
        .ok_or_else(|| ReleaseError::Network("GitHub API response has no tag_name".into()))?;
    Ok(tag.trim_start_matches('v').to_string())
}

/// Fetch `url` with curl, with an optional whole-transfer deadline (`--max-time`).
/// See `latest_version_within` for why the daemon-side caller bounds it.
fn curl_stdout_within(url: &str, timeout_secs: Option<u64>) -> Result<Vec<u8>, ReleaseError> {
    let mut cmd = release_curl();
    cmd.arg(url);
    if let Some(secs) = timeout_secs {
        cmd.args(["--max-time", &secs.to_string()]);
    }
    let out = cmd
        .output()
        .map_err(|e| ReleaseError::Network(format!("cannot run curl: {e}")))?;
    if !out.status.success() {
        return Err(ReleaseError::Network(format!(
            "curl failed for {url}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(out.stdout)
}
