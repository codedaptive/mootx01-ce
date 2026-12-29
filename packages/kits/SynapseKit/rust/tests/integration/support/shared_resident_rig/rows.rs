//! Row reads, the served-rows check, the sidecar fault and caller staging.

use super::*;

pub(super) fn scratch_dir() -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix("synapsekit-test-")
        .tempdir()
        .expect("create scratch dir")
}

pub(crate) fn text_of(values: &Row, column: &str) -> String {
    match values.get(column) {
        Some(TypedValue::Text(text)) => text.clone(),
        other => panic!("{column}: expected Text, found {other:?}"),
    }
}

/// The `item_id` a notification carries, when it carries the row's values.
pub(crate) fn item_of(change: &TableChange) -> Option<&str> {
    match change.values.as_ref()?.get("item_id")? {
        TypedValue::Text(item) => Some(item.as_str()),
        _ => None,
    }
}

/// Every durable row of `table`, in full, ordered by the named columns.
pub(crate) fn rows_in(storage: &Arc<dyn Storage>, table: &str, order: &[&str]) -> Vec<Row> {
    let order_by: Vec<OrderClause> = order
        .iter()
        .map(|name| OrderClause::new(Column::new(table, *name), OrderDirection::Ascending))
        .collect();
    storage
        .row_store()
        .query(table, None, &order_by, None, None)
        .expect("query rows")
        .into_iter()
        .map(|row| row.values)
        .collect()
}

/// Asserts the served rows are exactly `expected`, each once, and that each answers its own
/// engram at distance 0.
pub(crate) fn expect_serves(store: &VectorStore, expected: &Expected, case: &str) {
    let hits = store.find_nearest(&engram(0), MODEL, 4_096).expect("find_nearest");
    let mut served: Vec<&str> = hits.iter().map(|hit| hit.item_id.as_str()).collect();
    served.sort_unstable();
    let wanted: Vec<&str> = expected.keys().map(String::as_str).collect();
    assert_eq!(served, wanted, "{case}: served rows must be exactly the committed rows, each once");
    for (item, index) in expected {
        let own = store.find_nearest(&engram(*index), MODEL, 5).expect("find_nearest");
        let exact = own.iter().filter(|hit| hit.item_id == *item && hit.distance == 0).count();
        assert_eq!(exact, 1, "{case}: {item} must be served once at distance 0 for its own engram");
    }
}

/// Blocks the sidecar path with a directory so the publish's sidecar write fails, then
/// unblocks it, leaving the handle owed a publication.
pub(super) fn fail_sidecar_publish(store: &VectorStore, sidecar: &Path) {
    if sidecar.is_file() {
        std::fs::remove_file(sidecar).expect("clear sidecar");
    }
    std::fs::create_dir(sidecar).expect("block the sidecar path");
    assert!(
        store.publish_resident_index().is_err(),
        "a failed sidecar write must surface an error"
    );
    std::fs::remove_dir(sidecar).expect("unblock the sidecar path");
}

/// Stages `rows` in one caller transaction, which commits when `commit` and rolls back otherwise.
pub(super) fn stage_in_transaction(
    storage: &Arc<dyn Storage>,
    store: &VectorStore,
    rows: &[VectorPayloadInput],
    commit: bool,
) {
    let outcome = storage.transaction(
        IsolationLevel::ReadCommitted,
        &mut |txn: &dyn StorageTransaction| -> StorageResult<()> {
            store
                .add_payloads_into(rows, &txn.row_store())
                .expect("stage in caller transaction");
            if commit {
                Ok(())
            } else {
                Err(StorageError::TransactionConflict {
                    detail: "caller rolled back".to_string(),
                })
            }
        },
    );
    assert_eq!(outcome.is_ok(), commit, "the caller transaction's outcome");
}
