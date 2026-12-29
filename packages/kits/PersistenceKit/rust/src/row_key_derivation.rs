// row_key_derivation.rs
//
// Deterministic, content-derived `RowKey` minting for single-column TEXT
// primary keys (LocusKit TEXT-PK federation HLC ordering) and, in the child
// modules `integer_row_key` and `composite_row_key`, for single-column keys
// declared `ColumnType::Int` and for composite primary keys. Two storage instances
// writing the same logical row must resolve the same `RowKey`; a random key per
// write would not agree across spokes.
//
// SIBLING TO KEEP IN LOCKSTEP: this is a deliberate duplication (not a
// shared-crate promotion, to avoid a new persistence-kit→substrate-kernel
// crate dependency edge) of `deterministic_uuid`
// (`LocusKit/rust/src/merkle_rollup/deterministic_uuid.rs`) and its Swift twin
// `Estate.deterministicUUID(from:)` (`LocusKit/Estate+MerkleRollupHelpers.swift:29`),
// which in turn is byte-for-byte the same SHA-256 primitive as
// `substrate_kernel::sha256::hash` (`SubstrateKernel/rust/src/sha256.rs`) /
// `SubstrateKernel.SHA256` (Swift). Any change to the derivation algorithm
// (parse rule, hash function, version/variant bit placement) must be
// applied identically to ALL FOUR copies (this module, `RowKeyDerivation.swift`
// with `RowKeyDerivation+SHA256.swift`,
// `merkle_rollup/deterministic_uuid.rs`, `Estate+MerkleRollupHelpers.swift`) or cross-spoke rowKey agreement
// breaks silently. The cross-port conformance gate is the shared-vector
// tests in `row_key_derivation::tests::shared_vector_*` (`row_key_derivation/tests.rs`) and
// `RowKeyDerivationConformanceTests.swift::sharedVectorWidgetAlpha` /
// `sharedVectorSupersedesSlug` (PersistenceKitTests, Swift). Both assert
// the same hardcoded vectors independently; `row_key_public_api_agreement_tests.rs`
// gates that `deterministic_row_key` returns the same value the SQLite backend assigns.
//
// DERIVATION SCOPE: callers invoke `deterministic_row_key` ONLY as the `.text`
// branch of a single-column primary key, `integer_row_key` for an integer in a
// single-column key declared `ColumnType::Int` (`keys_by_integer`), and
// `composite_row_key` for a primary key of two or more columns whose first
// column holds no UUID. `dataset_row_key` separately resolves a dataset row_id
// without content derivation.

use uuid::Uuid;

mod composite_row_key;
mod dataset_row_key;
mod deterministic_row_key;
mod id_spellings_from_text;
mod integer_row_key;
mod parse_uuid_text;
pub use composite_row_key::composite_row_key;
pub(crate) use dataset_row_key::dataset_row_key;
pub use deterministic_row_key::deterministic_row_key;
pub use id_spellings_from_text::id_spellings_from_text;
pub use integer_row_key::integer_row_key;
pub(crate) use integer_row_key::keys_by_integer;
pub use parse_uuid_text::parse_uuid_text;

/// The first 16 bytes of a SHA-256 digest as a version-5, RFC 4122 variant
/// UUID: the bit placement both derivations share with the Swift port.
fn uuid_from_digest(digest: &[u8; 32]) -> Uuid {
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    // Set version nibble (byte 6 high nibble) to 5.
    bytes[6] = (bytes[6] & 0x0F) | 0x50;
    // Set variant bits (byte 8 high 2 bits) to 10.
    bytes[8] = (bytes[8] & 0x3F) | 0x80;
    Uuid::from_bytes(bytes)
}

/// SHA-256 (duplicated from `substrate_kernel::sha256` — see file header).
///
/// FIPS 180-4 SHA-256. Pure, dependency-free, deterministic. Byte-for-byte
/// duplicate of `substrate_kernel::sha256::hash` — persistence-kit does not
/// depend on the substrate-kernel crate (see file header for why this is a
/// deliberate duplication, not a promotion).
mod sha256;

#[cfg(test)]
mod tests;
