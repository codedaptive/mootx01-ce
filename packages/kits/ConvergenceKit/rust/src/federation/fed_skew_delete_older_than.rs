use super::*;

/// Purge skew-queue entries for a (table_name, row_key) pair whose stored
/// record HLC is strictly OLDER than the winning tombstone HLC.
///
/// WHY only older entries are removed:
/// A future-schema entry whose HLC is >= the tombstone represents a write
/// that postdates (or ties) the delete. On replay (after a schema update),
/// that newer record may win the LWW gate and override the delete — removing
/// it here would silence a legitimate re-create. Only entries the tombstone
/// would already defeat on replay are safe to discard.
pub(super) fn fed_skew_delete_older_than(
    row_store: &Arc<dyn RowStore>,
    table_name: &str,
    row_key: &Uuid,
    tombstone_hlc: PackedHLC,
) {
    // Query all entries for this (table_name, row_key). Per-row count is
    // typically 0–2, so decoding all payloads to compare HLCs is inexpensive.
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new(FED_PENDING_SKEW_TABLE.to_string(), "table_name".to_string()),
            TypedValue::Text(table_name.to_string()),
        ),
        StoragePredicate::Eq(
            Column::new(FED_PENDING_SKEW_TABLE.to_string(), "row_key".to_string()),
            TypedValue::Text(row_key.to_string()),
        ),
    ]);
    let rows = match row_store.query(FED_PENDING_SKEW_TABLE, Some(&predicate), &[], None, None) {
        Ok(r) => r,
        Err(_) => return,
    };
    let tombstone: HLC = tombstone_hlc.into();
    for row in rows {
        let id = match row.get("id") {
            Some(TypedValue::Uuid(u)) => *u,
            _ => continue,
        };
        let payload = match row.get("payload") {
            Some(TypedValue::Blob(b)) => b.clone(),
            _ => continue,
        };
        let record: SyncRecord = match serde_json::from_slice(&payload) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let record_hlc: HLC = record.hlc.into();
        // Only purge entries that the tombstone would defeat on replay.
        // Entries with HLC >= tombstone survive (they postdate the delete).
        if record_hlc < tombstone {
            let id_pred = StoragePredicate::Eq(
                Column::new(FED_PENDING_SKEW_TABLE.to_string(), "id".to_string()),
                TypedValue::Uuid(id),
            );
            let _ = row_store.delete(FED_PENDING_SKEW_TABLE, &id_pred);
        }
    }
}
