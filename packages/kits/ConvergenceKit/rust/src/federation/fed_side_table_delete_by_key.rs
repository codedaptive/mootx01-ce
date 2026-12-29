use super::*;

/// Delete the rows of `side_table` whose `table_name` equals `table_name` and
/// whose `row_key` is either spelling of one of `row_keys`, through `txn`.
///
/// The keys are deduplicated, then each key contributes its lowercase
/// `to_string()` spelling and its uppercase spelling (deduplicated again). The
/// values are deleted in `in_list_chunks` runs (at most `IN_LIST_CHUNK_SIZE`
/// per statement, under SQLite's bound-parameter limit) and the counts summed.
/// An empty key list returns 0 without a storage call. The first storage error
/// is returned unchanged.
pub(super) fn fed_side_table_delete_by_key(
    txn: &dyn StorageTransaction,
    side_table: &str,
    table_name: &str,
    row_keys: &[Uuid],
) -> StorageResult<usize> {
    let keys: BTreeSet<Uuid> = row_keys.iter().copied().collect();
    if keys.is_empty() {
        return Ok(0);
    }
    let spellings: BTreeSet<String> = keys
        .iter()
        .flat_map(|k| {
            let lower = k.to_string();
            let upper = lower.to_uppercase();
            [lower, upper]
        })
        .collect();
    let values: Vec<TypedValue> = spellings.into_iter().map(TypedValue::Text).collect();
    let row_store = txn.row_store();
    let mut dropped = 0usize;
    for chunk in in_list_chunks(&values) {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new(side_table.to_string(), "table_name".to_string()),
                TypedValue::Text(table_name.to_string()),
            ),
            StoragePredicate::In(
                Column::new(side_table.to_string(), "row_key".to_string()),
                chunk.to_vec(),
            ),
        ]);
        dropped += row_store.delete_sync(side_table, &predicate)?;
    }
    Ok(dropped)
}
