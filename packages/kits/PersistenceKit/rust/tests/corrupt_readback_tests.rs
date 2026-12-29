// corrupt_readback_tests.rs
//
// Verifies that the Rust SQLite backend returns StorageError::CorruptStoredValue
// when a stored TEXT value cannot be parsed to its declared column type.
//
// Strategy: write a valid row via the public RowStore API, then corrupt the
// stored value directly via a raw rusqlite connection (bypassing the kit's
// value codec), then attempt a read-back and assert the structured error —
// not a nil UUID, not timestamp 0, not any silently wrong value.
//
// The type-tolerant decode path (valid value in the wrong column affinity)
// is distinct from parse failure: only the TEXT→UUID and TEXT→Timestamp parse-failure
// paths return an error.

mod support;
mod uuid_column;
mod timestamp_column;
mod audit_event_id;
