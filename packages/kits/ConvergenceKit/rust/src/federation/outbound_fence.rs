use super::*;

pub(super) const FED_OUTBOUND_FENCE_TABLE: &str = "_fed_outbound_fence";

/// Permanently fence `row_keys` of `table_name` inside the caller's transaction.
///
/// Returns the number of newly fenced logical UUIDs. Duplicate keys and keys
/// already stored in either UUID spelling do not increment the count. New rows
/// use lowercase UUID text and sync-tagged inserts. An empty list performs no I/O;
/// every storage error propagates unchanged, and a rollback removes the new fences.
///
/// The caller must first ensure the Federation side schema on this same storage
/// instance (SPEC B-12). This call never ensures or probes the declaration. Fences
/// are kept forever so a delayed notification cannot requeue an erased key; a
/// re-add must use a new key. Fence beside the outbox drop in the erasure transaction.
pub fn fed_outbound_fence_entries(
    txn: &dyn StorageTransaction,
    table_name: &str,
    row_keys: &[Uuid],
) -> StorageResult<usize> {
    if row_keys.is_empty() {
        return Ok(0);
    }
    let keys: BTreeSet<String> = row_keys.iter().map(Uuid::to_string).collect();
    let rows = txn.row_store();
    let fenced = read_fed_outbound_fences(&*rows, table_name, &keys.iter().cloned().collect::<Vec<_>>())?;
    let mut inserted = 0;
    for key in keys.difference(&fenced) {
        rows.insert_sync(
            FED_OUTBOUND_FENCE_TABLE,
            BTreeMap::from([
                ("table_name".to_string(), TypedValue::Text(table_name.to_string())),
                ("row_key".to_string(), TypedValue::Text(key.clone())),
            ]),
        )?;
        inserted += 1;
    }
    Ok(inserted)
}

pub(super) fn read_fed_outbound_fences(
    rows: &dyn RowStore,
    table_name: &str,
    row_keys: &[String],
) -> StorageResult<BTreeSet<String>> {
    let spellings: BTreeSet<String> = row_keys
        .iter()
        .flat_map(|key| [key.to_lowercase(), key.to_uppercase()])
        .collect();
    let values: Vec<TypedValue> = spellings.into_iter().map(TypedValue::Text).collect();
    let mut fenced = BTreeSet::new();
    // The table-name equality binds one value: leave 899 for UUID spellings so
    // every fence statement stays within the 900-total-value contract.
    for chunk in values.chunks(899) {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new(FED_OUTBOUND_FENCE_TABLE.to_string(), "table_name".to_string()),
                TypedValue::Text(table_name.to_string()),
            ),
            StoragePredicate::In(
                Column::new(FED_OUTBOUND_FENCE_TABLE.to_string(), "row_key".to_string()),
                chunk.to_vec(),
            ),
        ]);
        for row in rows.query(FED_OUTBOUND_FENCE_TABLE, Some(&predicate), &[], None, None)? {
            if let Some(TypedValue::Text(key)) = row.get("row_key") {
                fenced.insert(key.to_lowercase());
            }
        }
    }
    Ok(fenced)
}

/// Re-read fences immediately before a peer handoff, then delete fenced queued
/// entries independently of transport confirmation. Reads are not cached across
/// peers: an erasure can commit between two handoffs.
pub(super) fn filter_fenced_outbound(
    rows: &dyn RowStore,
    batch: &mut Vec<(Uuid, SyncRecord)>,
) -> SyncResult<()> {
    let mut tables: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (_, record) in batch.iter() {
        tables.entry(&record.table).or_default().push(record.row_key.to_string());
    }
    let mut fenced_ids = HashSet::new();
    for (table, keys) in tables {
        let fenced = read_fed_outbound_fences(rows, table, &keys).map_err(|e| SyncError::TransportFailure {
            detail: format!("push: outbound fence read: {}", e),
        })?;
        for (id, record) in batch.iter() {
            if record.table == table && fenced.contains(&record.row_key.to_string()) {
                fenced_ids.insert(*id);
            }
        }
    }
    for id in &fenced_ids {
        rows.delete_sync(
            FED_OUTBOX_TABLE,
            &StoragePredicate::Eq(
                Column::new(FED_OUTBOX_TABLE.to_string(), "id".to_string()),
                TypedValue::Uuid(*id),
            ),
        ).map_err(|e| SyncError::TransportFailure {
            detail: format!("push: fenced outbox delete: {}", e),
        })?;
    }
    batch.retain(|(id, _)| !fenced_ids.contains(id));
    Ok(())
}
