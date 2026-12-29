//! Why the owner check refused.

use aria_mcp::sensitivity_grant_ledger::SensitivityTier;

/// Why `verify_owner` did not accept the owner.
#[derive(Debug)]
pub enum OwnerAuthError {
    /// No password is set for this tier: it is sealed. The owner sets one
    /// with `mootx01 db set-password <tier>`.
    NotConfigured(SensitivityTier),
    /// The password entered does not match the stored hash.
    WrongPassword,
    /// The sidecar exists but is not readable as one (see
    /// `sensitivity_hashes::LoadError::Corrupt`). Never treated as
    /// "not configured".
    Corrupt(String),
    /// Reading the sidecar or the password failed, or the password hash
    /// could not be derived.
    Io(String),
}
