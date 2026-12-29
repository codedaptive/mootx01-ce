use super::*;

// ─── tombstone GC ─────────────────────────────────────────────────────────────

/// Compact stale tombstone entries from `_fed_sync_meta`.
///
/// Queries all rows where `is_deleted = 1` (tombstone entries), decodes the
/// full-width `sync_hlc_wire` physical time, and deletes entries whose
/// physical time is older than `TOMBSTONE_GC_RETENTION_SECS` ago. The
/// retention window ensures in-flight stale resurrects from peers that have
/// not recently synced are still gated by a live tombstone HLC entry.
///
/// Returns the count of compacted entries.
pub(super) fn tombstone_compact(row_store: &Arc<dyn RowStore>, now_ms: i64) -> usize {
    let retention_ms = TOMBSTONE_GC_RETENTION_SECS * 1_000;

    // `sync_hlc_wire` is full-width (HLC.wire_bytes(), see read_fed_sync_hlc),
    // so `now_ms` is compared directly against the decoded physical time. Do not
    // mask the cutoff to 40 bits: that would reintroduce truncation.
    let cutoff_ms: i64 = now_ms - retention_ms;

    // Query all tombstone entries for this side table.
    // WHY query-then-delete rather than a single DELETE WHERE: the wire BLOB
    // is opaque to SQL; we decode in Rust instead.
    let predicate = StoragePredicate::Eq(
        Column::new(FED_SYNC_META_TABLE.to_string(), "is_deleted".to_string()),
        TypedValue::Int(1),
    );
    let Ok(tombstones) = row_store.query(FED_SYNC_META_TABLE, Some(&predicate), &[], None, None)
    else {
        return 0;
    };

    let mut compacted = 0;
    for row in tombstones {
        let physical_ms: i64 = match row.get("sync_hlc_wire") {
            Some(TypedValue::Blob(wire)) => match HLC::from_wire_bytes(wire) {
                Ok(hlc) => hlc.physical_time,
                Err(_) => continue,
            },
            _ => continue,
        };

        if physical_ms > cutoff_ms {
            // Tombstone is within the retention window — keep it.
            continue;
        }

        // Tombstone is beyond the retention window. Delete by (table_name, primary_key).
        let tname = match row.get("table_name") {
            Some(TypedValue::Text(t)) => t.clone(),
            _ => continue,
        };
        let pk = match row.get("primary_key") {
            Some(TypedValue::Text(p)) => p.clone(),
            _ => continue,
        };
        let delete_pred = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new(FED_SYNC_META_TABLE.to_string(), "table_name".to_string()),
                TypedValue::Text(tname),
            ),
            StoragePredicate::Eq(
                Column::new(FED_SYNC_META_TABLE.to_string(), "primary_key".to_string()),
                TypedValue::Text(pk),
            ),
        ]);
        if row_store.delete(FED_SYNC_META_TABLE, &delete_pred).is_ok() {
            compacted += 1;
        }
    }
    compacted
}
