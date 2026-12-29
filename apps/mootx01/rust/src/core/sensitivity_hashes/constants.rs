//! The PBKDF2 parameters and the sidecar schema version: one table.

/// PBKDF2 iteration count.
///
/// 260 000 is OWASP's 2024 recommended minimum for PBKDF2-HMAC-SHA256
/// (OWASP Password Storage Cheat Sheet). 260 000 iterations take roughly
/// 3 ms on Apple Silicon — acceptable for a single interactive unlock.
///
/// This crate's own unit-test build uses 1 000 instead. Unit tests compile
/// unoptimised, where one 260 000-iteration derivation takes about 3 s, and
/// the owner-gate tests in `commands::db` and `core::unlock_authority` derive
/// dozens of hashes under a serialising lock (measured: the crate's lib suite
/// went from 35 s to 170 s at the full count). The KDF is SubstrateKernel's
/// `pbkdf2::derive_key`, pinned by that crate's RFC 7914 vector tests and, at
/// the unit-test count, by `derive_hash`'s test
/// `derive_hash_matches_independent_pbkdf2_hmac_sha256_vector`; no
/// `sensitivity_hashes` test derives at the production count. The count is
/// not stored in the sidecar, and
/// the unit tests only ever write sidecars into scratch directories, so no
/// test-built hash is ever read by a production build. Integration tests and
/// every shipped binary build without `cfg(test)` and use the full count.
pub const PBKDF2_ITERATIONS: u32 = if cfg!(test) { 1_000 } else { PRODUCTION_PBKDF2_ITERATIONS };

/// The iteration count every non-test build uses (see `PBKDF2_ITERATIONS`).
/// The sidecar does not record it, so changing this value makes every stored
/// hash fail verification as a wrong password; a change must ship with a way
/// to tell old hashes apart (a stored count or a new `SCHEMA_VERSION`).
pub const PRODUCTION_PBKDF2_ITERATIONS: u32 = 260_000;

/// Per-hash salt length in bytes (256 bits).
pub const SALT_LEN: usize = 32;

/// Derived-key length / stored-hash length in bytes (256 bits).
pub const HASH_LEN: usize = 32;

// `pbkdf2::derive_key` returns `None` only for zero iterations, a zero output
// length, or an output length above (2^32 - 1) × 32 bytes; HASH_LEN is far
// below that cap, so these two are the only inputs that could reach the `None`
// arm in `derive_hash_with_iterations`, which returns
// `DeriveHashError::NoDerivedKey`. This check keeps production from ever
// reaching it; PBKDF2_ITERATIONS is `cfg!`-switched, so it is compiled against
// both the unit-test and the production count.
const _: () = assert!(PBKDF2_ITERATIONS > 0 && HASH_LEN > 0);

/// JSON schema version. A file whose `version` differs is corrupt (an
/// unknown schema), so a format change is detected rather than misread.
pub(super) const SCHEMA_VERSION: u64 = 1;
