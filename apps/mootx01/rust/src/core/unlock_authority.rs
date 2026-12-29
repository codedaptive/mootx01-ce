//! core/unlock_authority.rs — sensitivity unlock identity-verification
//! seam for the Rust/Linux/Windows vertical.
//!
//! The sensitivity policy requires two distinct approval mechanisms:
//!   * Swift/macOS  → LocalAuthentication (LAContext.evaluatePolicy)
//!   * Rust/Linux/Windows → two discrete PBKDF2-HMAC-SHA256 passwords
//!
//! This module implements the Rust half. `verify_owner` is the owner check:
//! it reads the stored hashes from the sidecar file (via
//! `sensitivity_hashes::load`), prompts for the tier-specific password through
//! a caller-supplied reader (the controlling terminal with echo disabled in
//! production, never stdin), and verifies via
//! PBKDF2. Two commands stand on it: `mootx01 unlock`, which on success calls
//! the daemon's `/api/control/unlock` endpoint to issue the in-RAM grant
//! (`authenticate_and_grant`), and `mootx01 db delete`, which requires the
//! secret-tier password before removing an estate. Removing an estate is an
//! elevated command, and elevated means owner authentication here, not OS
//! root.
//!
//! The HTTP call is the same `/api/control/unlock` endpoint that the Swift
//! CLI calls — JSON body `{"tier": "restricted"|"secret", "proof": {"ts": ms}}`.
//! The daemon verifies the timestamp freshness (±10 s) and issues the grant
//! with the TTL specified by out-of-band sensitivity grants.
//!
//! ## Why passwords-not-LA on Linux/Windows
//!
//! LocalAuthentication is Apple-only. The Linux/Windows equivalent (PAM,
//! WinBio) requires privileged access and additional dependencies that would
//! violate the C-1 external-dependency constraint. Two discrete passwords are
//! the lightest mechanism that still puts a meaningful gate in front of the
//! sensitivity tiers while compiling everywhere with std-only dependencies.
//!
//! The index of `unlock_authority/`, one item per file.

mod authenticate_and_grant;
mod lock_all;
mod lock_outcome;
mod owner_auth_error;
mod password_prompt;
mod post_control;
mod read_password_line;
#[cfg(test)]
mod test_support;
mod unlock_outcome;
mod verify_owner;

pub use authenticate_and_grant::authenticate_and_grant;
pub use lock_all::lock_all;
pub use lock_outcome::LockOutcome;
pub use owner_auth_error::OwnerAuthError;
pub use password_prompt::password_prompt;
pub(crate) use read_password_line::read_password_line;
pub use unlock_outcome::UnlockOutcome;
pub use verify_owner::verify_owner;
