//! core/sensitivity_hashes.rs — sidecar storage for the two per-tier
//! owner password hashes used on the Rust/Linux/Windows vertical by
//! `mootx01 unlock private|secret` and by `mootx01 db delete` (which requires
//! the secret-tier password).
//!
//! The sensitivity policy (ADR-025) has two discrete passwords, one per tier,
//! stored as salted PBKDF2-HMAC-SHA256 hashes. This module manages the storage
//! file (`<dataDir>/sensitivity_hashes.json`), hash derivation, salt minting,
//! and constant-time password verification. The passwords belong to the
//! install, not to one estate: there is one sidecar per configuration
//! directory, so a tier set once covers every estate the install holds.
//!
//! A tier whose hash is absent is SEALED: nothing can unlock it, and anything
//! gated on it (unlock, and db delete for the secret tier) refuses until the
//! owner sets it with `mootx01 db set-password <restricted|secret>`. Sealed is
//! the fail-closed state ADR-025 names for `--no-sensitive-tiers`.
//!
//! Swift/macOS uses LocalAuthentication instead; this module is compiled
//! on all platforms but the sidecar file is only populated by the Rust
//! `db create` and `db set-password` flows.
//!
//! ## File format
//!
//! JSON, version 1. Each tier is a salt/hash pair that is either wholly
//! present or wholly absent; an absent pair means that tier is sealed:
//!   { "version": 1,
//!     "restricted_salt": "<64 hex chars>",
//!     "restricted_hash": "<64 hex chars>",
//!     "secret_salt":     "<64 hex chars>",
//!     "secret_hash":     "<64 hex chars>" }
//!
//! A version-1 file carrying all four keys loads with both tiers set: making
//! the pairs optional only widened what version 1 accepts, so the version
//! number stays 1.
//!
//! A file that exists but cannot be read as this format (bad JSON, unknown
//! version, half a pair, bad hex, wrong length) is CORRUPT, which is distinct
//! from absent. Callers that write or gate on the file refuse on corrupt
//! rather than treating it as "nothing configured": treating it as empty
//! would let `set-password` overwrite a tier the owner set without the
//! current password, and would turn a damaged file into a way around the
//! delete gate.
//!
//! Hex was chosen over base64 for simplicity: the file never leaves the
//! local data directory, and no external crate is required for either
//! encoding direction.
//!
//! The index of `sensitivity_hashes/`, one item per file; it holds the
//! `SensitivityHashes` type itself, whose methods are in
//! `sensitivity_hashes/methods.rs`. The constants are one table,
//! `sensitivity_hashes/constants.rs`.

mod constants;
mod derive_hash;
mod hashes_path;
mod hex_dec;
mod hex_enc;
mod load;
mod load_error;
mod methods;
mod save;
#[cfg(test)]
mod test_support;
mod tier_hash;
mod tier_word;
mod verify_password;

pub use constants::{HASH_LEN, PBKDF2_ITERATIONS, PRODUCTION_PBKDF2_ITERATIONS, SALT_LEN};
pub use derive_hash::derive_hash;
pub use hashes_path::hashes_path;
pub use hex_dec::hex_dec;
pub use hex_enc::hex_enc;
pub use load::load;
pub use load_error::LoadError;
pub use save::save;
pub use tier_hash::TierHash;
pub use tier_word::tier_word;
pub use verify_password::verify_password;

/// The install's per-tier credentials. `None` for a tier means sealed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SensitivityHashes {
    pub restricted: Option<TierHash>,
    pub secret: Option<TierHash>,
}
