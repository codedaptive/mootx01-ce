//! What `authenticate_and_grant` did.

use aria_mcp::sensitivity_grant_ledger::SensitivityTier;

/// Outcome returned by `authenticate_and_grant`.
#[derive(Debug)]
pub enum UnlockOutcome {
    /// The daemon issued the grant. `expires_at_iso` is the ISO-8601
    /// expiry time returned in the daemon's response body.
    Granted { expires_at_iso: String },
    /// The password was incorrect.
    WrongPassword,
    /// No password is set for this tier; it stays sealed until the owner runs
    /// `mootx01 db set-password <tier>`.
    NotConfigured(SensitivityTier),
    /// The sidecar exists but is corrupt; nothing was granted.
    Corrupt(String),
    /// The daemon is not running or refused the request.
    DaemonError(String),
    /// An I/O error occurred reading the password from the terminal, or
    /// reading the sidecar file, or the password hash could not be derived.
    IoError(String),
}
