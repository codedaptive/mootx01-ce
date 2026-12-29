//! The owner check, then the daemon's unlock grant.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use aria_mcp::sensitivity_grant_ledger::SensitivityTier;

use crate::core::daemon_client;
use crate::core::sensitivity_hashes;

use super::owner_auth_error::OwnerAuthError;
use super::post_control::post_control;
use super::read_password_line::read_password_line;
use super::unlock_outcome::UnlockOutcome;
use super::verify_owner::verify_owner;

/// Verify the user's identity for `tier` and, on success, POST to the
/// daemon's `/api/control/unlock` endpoint to issue the in-RAM grant.
///
/// The flow:
///   1. `verify_owner` with the echo-off terminal reader; its refusals map
///      onto `NotConfigured(tier)`, `WrongPassword`, `Corrupt` and `IoError`
///   2. POST `{"tier":"…","proof":{"ts":…}}` to the daemon (→ `DaemonError`
///      if the daemon is unreachable or returns a non-200 status)
///   3. Return `Granted { expires_at_iso }` on success
///
/// The `data_dir` parameter is used to locate the sidecar file and the
/// `daemon.port` file (via `daemon_client::resolved_port`).
pub fn authenticate_and_grant(tier: SensitivityTier, data_dir: &Path) -> UnlockOutcome {
    // Step 1 — the owner check.
    if let Err(refusal) = verify_owner(tier, data_dir, read_password_line) {
        return match refusal {
            OwnerAuthError::NotConfigured(tier) => UnlockOutcome::NotConfigured(tier),
            OwnerAuthError::WrongPassword => UnlockOutcome::WrongPassword,
            OwnerAuthError::Corrupt(why) => UnlockOutcome::Corrupt(why),
            OwnerAuthError::Io(why) => UnlockOutcome::IoError(why),
        };
    }

    // Step 2 — POST to daemon.
    let port = daemon_client::resolved_port();
    let tier_str = sensitivity_hashes::tier_word(tier);
    let ts_ms = current_ms();
    let body = format!(
        r#"{{"tier":"{tier_str}","proof":{{"ts":{ts_ms}}}}}"#
    );
    match post_control(port, "/api/control/unlock", body.as_bytes()) {
        Ok(resp_body) => parse_grant_response(&resp_body),
        Err(e) => UnlockOutcome::DaemonError(e.to_string()),
    }
}

/// Current wall time in epoch milliseconds.
///
/// The daemon validates that the proof timestamp is within ±10 s of its
/// own clock. Using the system clock here is correct — the skew between
/// the CLI process and the daemon (which runs on the same host) is zero.
fn current_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Parse the daemon's JSON response body into an `UnlockOutcome`.
///
/// Expected success shape: `{"ok":true,"tier":"…","expiresAt":"…"}`.
/// Any other shape is treated as a daemon error with the raw body as the
/// message so the caller can surface it.
fn parse_grant_response(body: &[u8]) -> UnlockOutcome {
    let text = String::from_utf8_lossy(body);
    let obj: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return UnlockOutcome::DaemonError(format!("unexpected daemon response: {text}")),
    };
    if obj.get("ok").and_then(|v| v.as_bool()) == Some(true) {
        let expires = obj
            .get("expiresAt")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        UnlockOutcome::Granted { expires_at_iso: expires }
    } else {
        let msg = obj
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or(&text)
            .to_string();
        UnlockOutcome::DaemonError(msg)
    }
}

#[cfg(test)]
#[path = "authenticate_and_grant_tests.rs"]
mod tests;
