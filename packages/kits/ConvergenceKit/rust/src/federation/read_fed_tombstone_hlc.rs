use super::*;

/// Read the row-grain tombstone HLC for a (table, row_key) — ONLY if that row
/// is currently tombstoned (`is_deleted == 1`). Returns `None` when there is no
/// `_fed_sync_meta` entry at all, OR when an entry exists but the row is live
/// (`is_deleted == 0`) — in both cases there is no active tombstone to gate
/// against.
///
/// `apply_record`'s `ConflictPolicy::FieldLevelLWW` normal-apply arm cannot tell
/// from `read_fed_column_hlcs` alone whether a column's absence means "never
/// written" or "history cleared by a tombstone" (the tombstone dispatch in
/// `apply_record` attempts to clear all column entries on a best-effort basis).
/// Without this row-grain check, a stale edit that predates a
/// delete looks like a first-ever write and resurrects a correctly-deleted row.
/// The row-grain tombstone HLC survives the delete for this purpose and is the
/// reliable signal.
///
/// `apply_record`'s `ConflictPolicy::LastWriterWinsByHLC` delete arm also uses
/// it: a delete older than the stamp is dropped only when this returns `None`
/// (a live stamp), and inside the delete's transaction it supplies the local
/// tombstone HLC that the written stamp must not fall below.
///
/// Distinct from `read_fed_sync_hlc`, which returns the row-grain HLC
/// unconditionally (correct for the `ConflictPolicy::LastWriterWinsByHLC`
/// upsert gate's single whole-row comparison; its delete arm pairs it with
/// this reader). Gating `FieldLevelLWW`'s column merge on the
/// UNCONDITIONAL row-grain HLC instead of ONLY the tombstone case would reject
/// a legitimate concurrent edit to a DIFFERENT column merely because some
/// other column in the same row was touched more recently — defeating
/// fieldLevelLWW's whole purpose (independent per-column resolution).
///
/// A failed query is an error, never `None`: reading it as "no tombstone"
/// would let a stale edit resurrect the row.
pub(super) fn read_fed_tombstone_hlc(
    row_store: &Arc<dyn RowStore>,
    table: &str,
    row_key: &uuid::Uuid,
) -> SyncResult<Option<HLC>> {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new(FED_SYNC_META_TABLE.to_string(), "table_name".to_string()),
            TypedValue::Text(table.to_string()),
        ),
        StoragePredicate::Eq(
            Column::new(FED_SYNC_META_TABLE.to_string(), "primary_key".to_string()),
            TypedValue::Text(row_key.to_string()),
        ),
    ]);
    let rows = row_store
        .query(FED_SYNC_META_TABLE, Some(&predicate), &[], None, None)
        .map_err(|e| SyncError::TransportFailure { detail: format!("read _fed_sync_meta: {}", e) })?;
    let Some(first) = rows.into_iter().next() else { return Ok(None) };
    match first.get("is_deleted") {
        Some(TypedValue::Int(1)) => {}
        _ => return Ok(None),
    }
    // Full-width sync_hlc_wire. The legacy 40-bit-truncated sync_hlc column
    // is not read.
    Ok(match first.get("sync_hlc_wire") {
        Some(TypedValue::Blob(wire)) => HLC::from_wire_bytes(wire).ok(),
        _ => None,
    })
}
