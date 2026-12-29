use super::{corpus_error, row_key, SyncWrite, CHUNKS_TABLE, ID_COLUMN};
use crate::erasure_store::{self, key_predicate};
use persistence_kit::{RowHandle, RowStore, StorageError, StorageResult, TypedValue};
use std::collections::BTreeMap;

/// The chunk rule: the id form, then the lifecycle check, then write-once, then the source check, then the erasure
/// check, then the write.
pub(super) fn chunk_write(
    rows: &dyn RowStore, mut values: BTreeMap<String, TypedValue>, write: SyncWrite<'_>,
    initialized: &dyn Fn() -> StorageResult<()>,
) -> StorageResult<RowHandle> {
    // First, before anything is read: an id that is not a key (`row_key`) is refused.
    // Forwarded, a braced, simple or urn text would be stored in `chunks.id`, and every later
    // read of that column would fail as a corrupt stored value (SPEC § 13.4).
    let Some(key) = values.get("id").and_then(row_key) else {
        let sent = if values.contains_key("id") { "not a UUID or its canonical text" } else { "missing" };
        return Err(StorageError::ConstraintViolation { detail: format!("inbound chunks row refused: id is {sent}") });
    };
    // The row is written under the typed key, never the received spelling, so storage holds
    // one encoding of every chunk key (SPEC § 13.4). Stored as sent, a lower- or
    // mixed-case text id would escape the held-key lookup below and the bounded scrub, which
    // both match by the typed key.
    values.insert("id".to_string(), TypedValue::Uuid(key));
    initialized()?;
    // Write-once (S-217 defence in depth): a held chunk is never changed by a peer.
    if rows.count(CHUNKS_TABLE, Some(&key_predicate(CHUNKS_TABLE, key)))? > 0 {
        return Ok(RowHandle::new(CHUNKS_TABLE, key));
    }
    // A chunk the erasure check cannot attribute to a source is refused: written as received,
    // a non-text `source_id` would land as text through the column's TEXT affinity and skip
    // the erasure that covers it (SPEC § 13.4).
    let source_id = match values.get("source_id") {
        Some(TypedValue::Text(source_id)) => source_id.clone(),
        other => {
            let sent = if other.is_some() { "not text" } else { "missing" };
            return Err(StorageError::ConstraintViolation {
                detail: format!("inbound chunks row refused: source_id is {sent}"),
            });
        }
    };
    let held = erasure_store::stamp_in(rows, &source_id).map_err(corpus_error)?;
    if let Some(erasure) = held {
        let covered = match erasure_store::row_stamp(&values) {
            Some(stamp) => stamp <= erasure,
            // An unreadable stamp cannot prove the chunk is newer: erasure wins.
            None => true,
        };
        if covered {
            values.insert("text".to_string(), TypedValue::Text(String::new()));
            values.insert("content_hash".to_string(), TypedValue::Null);
        }
    }
    // An upsert conflicts on `id` whatever columns the caller named (SPEC § 13.4). No row
    // is held under the key (write-once above), so the row is stored as a new one. Forwarded, a
    // caller's non-key column (`source_id`) or empty list would let the InMemory backend select
    // another held chunk and overwrite it, `id` included, and SQLite refuses `source_id` with
    // `DuplicateKey`.
    match write {
        SyncWrite::Insert => rows.insert_sync(CHUNKS_TABLE, values),
        SyncWrite::Upsert(_) => rows.upsert_sync(CHUNKS_TABLE, values, &[ID_COLUMN.to_string()]),
    }
}
