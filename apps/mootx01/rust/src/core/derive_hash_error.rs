//! core/derive_hash_error.rs — why an owner password hash could not be
//! derived (`sensitivity_hashes::derive_hash` and the calls built on it).

mod display;
mod error;

/// Why `sensitivity_hashes::derive_hash` produced no hash. Callers treat it as
/// a refusal: nothing is stored or unlocked without a derived hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeriveHashError {
    /// `pbkdf2::derive_key` returned `None`, which it does for zero
    /// iterations, a zero output length, or an output length above
    /// (2^32 - 1) × 32 bytes, or it returned a key that is not `HASH_LEN`
    /// bytes long.
    NoDerivedKey,
}
