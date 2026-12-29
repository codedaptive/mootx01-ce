//! The owner check: a tier password against the stored hash.

use std::io;
use std::path::Path;

use aria_mcp::sensitivity_grant_ledger::SensitivityTier;

use crate::core::sensitivity_hashes::{self, LoadError};

use super::owner_auth_error::OwnerAuthError;
use super::password_prompt::password_prompt;

/// Verify that the person at the keyboard is the owner, by the password of
/// `tier`.
///
/// The flow:
///   1. Load the sidecar (→ `Corrupt` if unreadable, `Io` on a read failure)
///   2. Take that tier's stored hash (→ `NotConfigured(tier)` if sealed);
///      nothing is prompted for in either refusal above
///   3. Read the password through `read_password`, which receives the prompt
///      (production passes `read_password_line`: the controlling terminal,
///      echo off, never stdin; tests inject)
///   4. Verify via PBKDF2-HMAC-SHA256, constant time (→ `WrongPassword`;
///      `Io` if the hash could not be derived, never a pass)
///
/// `data_dir` is the configuration directory holding the sidecar.
pub fn verify_owner(
    tier: SensitivityTier,
    data_dir: &Path,
    read_password: impl FnOnce(&str) -> io::Result<String>,
) -> Result<(), OwnerAuthError> {
    let hashes = sensitivity_hashes::load(data_dir).map_err(|e| match e {
        LoadError::Corrupt(_) => OwnerAuthError::Corrupt(e.to_string()),
        LoadError::Io(_) => OwnerAuthError::Io(e.to_string()),
    })?;
    let Some(credential) = hashes.tier(tier) else {
        return Err(OwnerAuthError::NotConfigured(tier));
    };
    let password = read_password(password_prompt(tier)).map_err(|e| OwnerAuthError::Io(e.to_string()))?;
    match credential.verify(&password) {
        Ok(true) => Ok(()),
        Ok(false) => Err(OwnerAuthError::WrongPassword),
        Err(e) => Err(OwnerAuthError::Io(e.to_string())),
    }
}

#[cfg(test)]
#[path = "verify_owner_tests.rs"]
mod tests;
