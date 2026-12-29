//! The no-key-column (G11) case runner: one case on a fresh database, declared or not, pooled or in a block.

use crate::common::TestDatabase;
use persistence_kit::{
    EstateCacheConfig, IsolationLevel, PostgresStorage, Storage, StorageEvent, StorageResult, StorageTransaction,
    TableChange,
};
use std::collections::BTreeSet;
use super::support::*;
use super::support_no_key::*;

/// One G11 case on the fresh database `db`. `declared` says whether `table` is in
/// the opened declaration. `in_transaction` says whether the write sequence runs
/// inside one transaction block (the TxRowStore path) or on the pooled store.
pub(super) fn run_no_key_case(db: &TestDatabase, table: &str, declared: bool, in_transaction: bool) {
    let label = format!(
        "{table} ({}, {})",
        if declared { "declared" } else { "undeclared" },
        if in_transaction { "transaction" } else { "pooled" },
    );
    let storage = PostgresStorage::new(pg_config(db.url(), EstateCacheConfig::disabled()))
        .expect("construct PostgreSQL storage");
    storage
        .open(&no_key_schema())
        .expect("open the declared no-key table");
    if !declared {
        create_undeclared_no_key_table(db);
    }
    // Subscribed before any write, and to all three events, so an unexpected
    // update or delete change is seen rather than filtered out.
    let rx = storage
        .observer()
        .observe(
            table,
            BTreeSet::from([
                StorageEvent::Insert,
                StorageEvent::Update,
                StorageEvent::Delete,
            ]),
        )
        .expect("observe the table");

    let counts = if in_transaction {
        let mut counts: Option<NoKeyCounts> = None;
        storage
            .transaction(
                IsolationLevel::ReadCommitted,
                &mut |tx: &dyn StorageTransaction| -> StorageResult<()> {
                    let rows = tx.row_store();
                    counts = Some(no_key_write_sequence(rows.as_ref(), table)?);
                    Ok(())
                },
            )
            .unwrap_or_else(|e| panic!("{label}: transaction block: {e}"));
        counts.expect("the transaction block ran")
    } else {
        let rows = storage.row_store();
        no_key_write_sequence(rows.as_ref(), table)
            .unwrap_or_else(|e| panic!("{label}: write sequence: {e}"))
    };

    assert_eq!(counts.updated, 2, "{label}: update where name = a returns the two matched rows");
    assert_eq!(counts.deleted_b, 1, "{label}: delete where name = b returns one row");
    assert_eq!(counts.deleted_a, 2, "{label}: delete where name = a returns two rows");
    assert_eq!(counts.remaining, 0, "{label}: the query finds no rows after the deletes");

    // Four inserts: a, a, b and the marker. Ordering is preserved within one
    // observer (SPEC B-11), so an update or delete change anywhere in the stream
    // would show here as a non-insert, before the marker or after it.
    let changes: Vec<TableChange> = (0..4).map(|_| next_change(&rx)).collect();
    let events: Vec<StorageEvent> = changes.iter().map(|change| change.event).collect();
    assert_eq!(
        events,
        vec![StorageEvent::Insert; 4],
        "{label}: the observer sees only inserts"
    );
    let names: Vec<String> = changes.iter().map(change_name).collect();
    assert_eq!(
        names,
        ["a", "a", "b", "marker"],
        "{label}: the inserts arrive in write order, the marker last"
    );
    assert_no_change(&rx);
    storage.close().expect("close the storage");
}
