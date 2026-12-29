// codechi:test rit
//! The atomicity of the projection write with its audit event, and the InMemory transaction rollback.
use super::*;

// -----------------------------------------------------------------
// Audit-write atomicity regression tests
//
// The single-item capture and single-item mutation paths wrap the
// projection-row write and the audit append in one
// `storage.transaction()`. Two classes of tests cover this:
//
//   1. Success-path atomicity: both the drawer projection row and
//      the audit event must be present after a successful write.
//      Verifies that the transaction commits both writes together.
//
//   2. InMemory rollback semantics: directly exercises the storage
//      transaction rollback path by returning Err from a transaction
//      block that has already inserted a row. Proves that a failure
//      inside the block (which gated_capture and mutate_state both use)
//      leaves no orphaned row.
//
// Failure-injection note: InMemoryAuditLog never returns Err from
// `append()` (it appends to an in-memory Vec and cannot be made to
// fail without mocking). Test class 2 therefore injects the failure
// via an explicit `Err(...)` return from the transaction block after
// the row insert, which is the same rollback path the real code
// would take if the audit append ever failed.
// -----------------------------------------------------------------

#[test]
fn capture_atomic_both_projection_row_and_audit_event_land_on_success() {
    // The source transaction contains gated_capture's insert and audit append.
    // On success both writes must be committed.
    let store = open_store();
    let d = sample_drawer("atomcap-d1", "w", "r", "content");
    store.add_drawer(&d, NOW).unwrap();

    let row_uuid = Uuid::parse_str(&tid("atomcap-d1")).unwrap();
    let events = store
        .storage()
        .audit_log()
        .events_for_row(row_uuid)
        .unwrap();
    assert!(
        !events.is_empty(),
        "audit event must be present after transactional capture"
    );
    assert!(
        store.get_drawer(&tid("atomcap-d1")).unwrap().is_some(),
        "drawer projection row must be present after transactional capture"
    );
}

#[test]
fn mutate_state_atomic_both_projection_update_and_audit_event_land_on_success() {
    // Regression: mutate_state wraps the bitmap update + audit in
    // one transaction. On success both writes must be committed.
    let store = open_store();
    let d = sample_drawer("atommt-d1", "w", "r", "content");
    store.add_drawer(&d, NOW).unwrap();
    // Withdraw: Active → Withdrawn.  Verb is Retract per estate_verbs/withdraw.rs.
    store
        .mutate_state(
            &tid("atommt-d1"),
            State::Withdrawn,
            RowVerb::Retract,
            "alice",
            None,
            NOW + 1,
        )
        .unwrap();

    let row_uuid = Uuid::parse_str(&tid("atommt-d1")).unwrap();
    let events = store
        .storage()
        .audit_log()
        .events_for_row(row_uuid)
        .unwrap();
    // Genesis (capture) + retract = 2 events.
    assert_eq!(
        events.len(),
        2,
        "capture event + mutation event must both be present"
    );
    // The updated projection row must reflect the new state.
    let row = store.get_drawer(&tid("atommt-d1")).unwrap().unwrap();
    assert_eq!(
        State::from_raw(bit_field::extract_field(row.adjective_bitmap, 0, 6)),
        State::Withdrawn,
        "drawer projection row must reflect the mutated state"
    );
}

#[test]
fn inmemory_transaction_rollback_prevents_orphaned_drawer_row() {
    // Directly exercises the rollback path that gated_capture and
    // mutate_state rely on. An Err() return from inside storage.transaction()
    // must restore the pre-block state — no inserted rows survive a rolled-back block.
    //
    // This is the structural proof that the transaction semantics
    // backing those writes work correctly. InMemoryAuditLog itself never
    // fails (see failure-injection note above), so we inject the
    // failure by explicitly returning Err from the block.
    let storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    storage.open(&schema::schema()).unwrap();

    // Attempt to insert a drawers row, then roll back by returning Err.
    let mut minimal_row = BTreeMap::new();
    let fake_id = uuid::Uuid::new_v4().to_string();
    minimal_row.insert("id".to_string(), TypedValue::Text(fake_id.clone()));
    let _ = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store()
            .insert(T_DRAWERS, minimal_row.clone())?;
        // Simulate an audit-append failure by returning Err.
        Err(persistence_kit::error::StorageError::BackendUnavailable {
            reason: "injected rollback for atomicity test".to_string(),
        })
    });

    // The rollback must have reverted the insert — no row survives.
    let rows = storage
        .row_store()
        .query(T_DRAWERS, None, &[], None, None)
        .unwrap();
    // Filter to the fake id we attempted to insert.
    let found = rows.iter().any(|r| {
        string_value_of(r.get("id")) == fake_id
    });
    assert!(
        !found,
        "rolled-back insert must leave no orphaned drawer row in storage"
    );
}
