//! commands/unlock.rs — `mootx01 unlock <private|secret>` and `mootx01 lock`
//! (Rust/Linux/Windows vertical, out-of-band sensitivity grants).
//!
//! ## unlock
//!
//! Reads the sensitivity-hashes sidecar (`<dataDir>/sensitivity_hashes.json`),
//! prompts the user for the tier-specific password on the controlling terminal
//! with echo disabled (never stdin), verifies
//! via PBKDF2-HMAC-SHA256, and on success POSTs a grant request to the daemon's
//! `/api/control/unlock` endpoint. The daemon issues the in-RAM grant with the
//! TTL for its tier (restricted: next local midnight; secret: 30 min).
//!
//! PBKDF2 is the verifier on Linux and Windows because neither has
//! LocalAuthentication; the Swift port on macOS verifies through
//! LocalAuthentication instead.
//!
//! ## lock
//!
//! POSTs to the daemon's `/api/control/lock` endpoint to clear all grants
//! immediately. Locking reduces the user's own access, so it does not require
//! identity verification.

mod run_lock;
mod run_unlock;

pub use run_lock::run_lock;
pub use run_unlock::run_unlock;
