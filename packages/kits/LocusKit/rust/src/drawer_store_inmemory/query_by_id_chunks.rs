//! Chunked id queries and id validation.
use super::*;

// ---------------------------------------------------------------------------
// Validation helpers
// ---------------------------------------------------------------------------

pub(crate) fn validate_non_empty(value: &str, label: &str) -> Result<(), LocusKitError> {
    if value.is_empty() {
        return Err(LocusKitError::InvalidContent(format!(
            "{} must not be empty",
            label
        )));
    }
    Ok(())
}

/// Batch ceiling for Or-of-Eq id lookups. Why 900: the SQLite predicate
/// compiler renders an N-arm `StoragePredicate::Or` as a flat
/// `(a OR b OR ...)` SQL string, which SQLite parses as a left-deep
/// expression tree and rejects at ~1000 terms with "Expression tree is
/// too large (maximum depth 1000)". 900 stays strictly below that cap
/// with headroom for any wrapping predicate.
const ID_BATCH_CHUNK_SIZE: usize = persistence_kit::IN_LIST_CHUNK_SIZE;

/// Query `table` for rows whose `column` equals any id in `ids`, issuing
/// one Or-of-Eq query per chunk of at most [`ID_BATCH_CHUNK_SIZE`] ids
/// and concatenating the row sets across chunks.
///
/// Takes a `BTreeSet` so the id set is de-duplicated by construction: a
/// repeated id must not fetch its rows twice (an unchunked single Or
/// query never duplicated rows, and chunking must preserve that).
///
/// Ordering contract: `order_by` applies PER CHUNK, not globally. All
/// rows for one id come from exactly one chunk (ids are unique), so any
/// per-id row ordering survives; callers needing a global cross-id sort
/// must sort the merged result themselves. Every current caller either
/// ignores order or groups rows per id, so per-chunk ordering suffices.
pub(super) fn query_by_id_chunks(
    row_store: &dyn RowStore,
    table: &str,
    column: &str,
    ids: &BTreeSet<String>,
    order_by: &[OrderClause],
) -> Result<Vec<StorageRow>, LocusKitError> {
    let unique: Vec<&String> = ids.iter().collect();
    let mut out: Vec<StorageRow> = Vec::new();
    // Chunk at 900 ids per query, below SQLite's ~1000 expression-depth cap
    // (see ID_BATCH_CHUNK_SIZE).
    for chunk in unique.chunks(ID_BATCH_CHUNK_SIZE) {
        let predicates: Vec<StoragePredicate> = chunk
            .iter()
            .map(|id| {
                StoragePredicate::Eq(
                    Column::new(table, column),
                    TypedValue::Text((*id).clone()),
                )
            })
            .collect();
        let rows = row_store
            .query(table, Some(&StoragePredicate::any(predicates)), order_by, None, None)
            .map_err(LocusKitError::Storage)?;
        out.extend(rows);
    }
    Ok(out)
}

/// Parse a row id string to a UUID for the audit event, or error.
/// row identity is a UUID; a non-UUID id at
/// a gated write is a contract violation, surfaced loudly, never bridged.
/// The UUID `s` names when it is the hyphenated 36-character form. That is the
/// only form the other port accepts; `Uuid::parse_str` alone also takes 32 bare
/// hex digits, braces and a urn prefix, which are refused here. Used by the
/// expunge sibling walk (LOCUSKIT_SPEC § 5 B-8b).
pub(super) fn hyphenated_uuid(s: &str) -> Option<Uuid> {
    if s.len() != 36 { return None; }
    Uuid::parse_str(s).ok()
}

pub(crate) fn require_uuid(s: &str, label: &str) -> Result<Uuid, LocusKitError> {
    Uuid::parse_str(s)
        .map_err(|_| LocusKitError::InvalidContent(format!("{} is not a UUID: {}", label, s)))
}
