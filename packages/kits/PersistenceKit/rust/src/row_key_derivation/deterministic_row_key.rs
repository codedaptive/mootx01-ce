//! deterministic_row_key: the content-derived RowKey of a single-column TEXT primary key.

use uuid::Uuid;
use super::{parse_uuid_text, sha256, uuid_from_digest};

/// Derive a deterministic `RowKey` (`Uuid`) from a single-column TEXT
/// primary-key value.
///
/// # Contract (four invariants callers may rely on)
///
/// 1. The returned value IS the `RowKey` the storage layer assigns to a
///    single-column TEXT-primary-key row carrying `string_id`, in every
///    backend (SQLite, InMemory, PostgreSQL). A caller that must reference
///    such a row from an audit event uses this function to obtain that
///    row's `rowId` without going through the storage layer. A composite
///    primary key takes its `RowKey` from [`composite_row_key`](super::composite_row_key) instead.
///
/// 2. When `string_id` is UUID text ([`parse_uuid_text`]: exactly 36 bytes,
///    hyphenated, either letter case), the function returns that UUID
///    unchanged — the caller does not need to pre-parse.
///
/// 3. When `string_id` is not UUID text (including the simple, braced and urn
///    forms of a UUID, which `Uuid::parse_str` would accept), the function derives a stable
///    UUID from SHA-256 of the string bytes (first 16 bytes, version nibble
///    set to 0x50, variant bits set to 0x80). The same input always produces
///    the same output across languages, machines, and time.
///
/// 4. `string_id` must not be empty (fail-loud precondition). An empty
///    single-column TEXT PK value is a data-quality violation — every caller
///    writing a row MUST supply the PK value. `debug_assert!` panics in
///    debug/test builds so this is caught immediately; `eprintln!` ensures
///    release builds are never silent. The random-UUID fallback executes ONLY
///    for this degenerate input; it does not affect any well-formed PK value.
pub fn deterministic_row_key(string_id: &str) -> Uuid {
    if string_id.is_empty() {
        debug_assert!(
            !string_id.is_empty(),
            "row_key_derivation::deterministic_row_key: PK value must not be empty"
        );
        eprintln!(
            "[persistence_kit] deterministic_row_key called with an empty single-column TEXT PK value — this indicates a caller bug, not a legitimate absent-PK case"
        );
        return Uuid::new_v4();
    }
    if let Some(uuid) = parse_uuid_text(string_id) {
        return uuid;
    }
    uuid_from_digest(&sha256::hash(string_id.as_bytes()))
}
