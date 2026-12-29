//! The row-id-key case runner. Over 150 lines: one 143-line function, kept whole so it reads in one pass.

use crate::common::TestDatabase;
use persistence_kit::dataset_store::dataset_table_name;
use persistence_kit::{
    EstateCacheConfig, IsolationLevel, PostgresStorage, Storage, StorageEvent, StorageResult, StorageTransaction,
};
use std::collections::BTreeSet;
use uuid::Uuid;
use super::support::*;
use super::support_no_key::*;
use super::support_row_id::*;

/// One twin case on the fresh database `db`. The write sequence runs on the pooled
/// store, or inside one transaction block.
pub(super) fn run_row_id_case(db: &TestDatabase, in_transaction: bool) {
    let label = format!(
        "undeclared dataset table with row_id ({})",
        if in_transaction { "transaction" } else { "pooled" },
    );
    let storage = PostgresStorage::new(pg_config(db.url(), EstateCacheConfig::disabled()))
        .expect("construct PostgreSQL storage");
    storage
        .open(&no_key_schema())
        .expect("open the declaration, which does not name the dataset table");
    let datasets = storage.dataset_store().expect("dataset store");
    let id = Uuid::new_v4();
    datasets
        .create_dataset(id, &row_id_dataset_schema(), &[])
        .unwrap_or_else(|e| panic!("{label}: create the dataset table: {e}"));
    let table = dataset_table_name(id);
    datasets
        .append_rows(
            id,
            &[
                row_id_row(ROW_ID_R1, "a"),
                row_id_row(ROW_ID_R2, "a"),
                row_id_row(ROW_ID_R3, "b"),
            ],
        )
        .unwrap_or_else(|e| panic!("{label}: seed the rows: {e}"));
    // Subscribed after the seed, to update and delete only: the seed's inserts are
    // not under test.
    let rx = storage
        .observer()
        .observe(
            &table,
            BTreeSet::from([StorageEvent::Update, StorageEvent::Delete]),
        )
        .expect("observe the dataset table");

    let counts = if in_transaction {
        let mut counts: Option<NoKeyCounts> = None;
        storage
            .transaction(
                IsolationLevel::ReadCommitted,
                &mut |tx: &dyn StorageTransaction| -> StorageResult<()> {
                    let rows = tx.row_store();
                    counts = Some(row_id_write_sequence(rows.as_ref(), &table)?);
                    Ok(())
                },
            )
            .unwrap_or_else(|e| panic!("{label}: transaction block: {e}"));
        counts.expect("the transaction block ran")
    } else {
        let rows = storage.row_store();
        row_id_write_sequence(rows.as_ref(), &table)
            .unwrap_or_else(|e| panic!("{label}: write sequence: {e}"))
    };

    // Every check below is recorded, so each failing statement shows on its own.
    let mut failures = Vec::new();
    if counts.updated != 2 {
        failures.push(format!(
            "{label}: update where name = a: expected 2 rows returned, got {}",
            counts.updated
        ));
    }
    if counts.deleted_b != 1 {
        failures.push(format!(
            "{label}: delete where name = b: expected 1 row returned, got {}",
            counts.deleted_b
        ));
    }
    if counts.deleted_a != 2 {
        failures.push(format!(
            "{label}: delete where name = a: expected 2 rows returned, got {}",
            counts.deleted_a
        ));
    }
    if counts.remaining != 0 {
        failures.push(format!(
            "{label}: the query finds no rows after the deletes, got {}",
            counts.remaining
        ));
    }

    // Each wait is bounded by RECV_TIMEOUT. A write that has returned has already
    // emitted what it will emit, so the bound elapses only when a change is missing.
    // Pooled changes arrive as each statement returns; a transaction's arrive at its
    // commit. Either way five are due, in write order: two updates, then three
    // deletes. Within each statement the server's row order is not fixed, so each
    // statement's keys are compared sorted.
    let changes = recv_changes(&rx, 5);
    let events: Vec<StorageEvent> = changes.iter().map(|change| change.event).collect();
    let expected_events = [
        StorageEvent::Update,
        StorageEvent::Update,
        StorageEvent::Delete,
        StorageEvent::Delete,
        StorageEvent::Delete,
    ];
    if events != expected_events {
        failures.push(format!(
            "{label}: change events in write order: expected {expected_events:?}, got {events:?}"
        ));
    }
    check_step(
        &mut failures,
        &label,
        "update where name = a",
        &changes,
        0..2,
        &[
            (StorageEvent::Update, row_uuid(ROW_ID_R1)),
            (StorageEvent::Update, row_uuid(ROW_ID_R2)),
        ],
    );
    check_step(
        &mut failures,
        &label,
        "delete where name = b",
        &changes,
        2..3,
        &[(StorageEvent::Delete, row_uuid(ROW_ID_R3))],
    );
    check_step(
        &mut failures,
        &label,
        "delete where name = a",
        &changes,
        3..5,
        &[
            (StorageEvent::Delete, row_uuid(ROW_ID_R1)),
            (StorageEvent::Delete, row_uuid(ROW_ID_R2)),
        ],
    );

    // Negative check, after every write has returned: no change beyond the five.
    if let Ok(extra) = rx.try_recv() {
        failures.push(format!(
            "{label}: a change beyond the five arrived: {:?} {:?}",
            extra.event, extra.row_key
        ));
    }
    storage.close().expect("close the storage");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
