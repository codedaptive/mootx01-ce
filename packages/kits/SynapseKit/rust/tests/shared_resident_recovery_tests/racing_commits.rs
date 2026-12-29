// codechi:test rit
//! Commits that race a recovery or a delete: a foreign commit released during
//! the recovery and a foreign commit inside a delete both end up served, with
//! nothing duplicated, resurrected or published twice. The shared-handle write
//! racing the recovery on a second thread is in
//! tests/integration/racing_write_recovery_tests.rs.

use super::*;
use crate::exact_key_fixtures::{raw_row, text};

#[test]
fn clean_store_publish_starts_the_commit_observer() {
    let storage = inner_storage();
    open_schema(&storage);
    let rows = storage.row_store();
    raw_row(rows.as_ref(), &[("item_id", text("good"))], &[]);
    let store = VectorStore::open(storage).expect("open");
    let served_items = || {
        let hits = store.find_nearest(&Engram::new(0, 0, 0, 0), "m", 10).expect("find_nearest");
        let mut served: Vec<_> = hits.into_iter().map(|hit| hit.item_id).collect();
        served.sort_unstable();
        served
    };
    assert_eq!(served_items(), ["good"]);

    store.publish_resident_index().expect("clean publish");
    raw_row(rows.as_ref(), &[("item_id", text("late"))], &[]);
    assert_eq!(served_items(), ["good", "late"]);
}

#[test]
fn commit_between_first_read_and_publish_reaches_resident_state() {
    let storage = inner_storage();
    open_schema(&storage);
    let rows = storage.row_store();
    raw_row(rows.as_ref(), &[("item_id", text("good"))], &[]);
    let store = VectorStore::open(storage).expect("open");
    let served_items = || {
        let hits = store.find_nearest(&Engram::new(0, 0, 0, 0), "m", 10).expect("find_nearest");
        let mut served: Vec<_> = hits.into_iter().map(|hit| hit.item_id).collect();
        served.sort_unstable();
        served
    };
    assert_eq!(served_items(), ["good"]);

    raw_row(rows.as_ref(), &[("item_id", text("late"))], &[]);
    store.publish_resident_index().expect("clean publish");
    assert_eq!(served_items(), ["good", "late"]);
}

/// A foreign commit that lands after the recovery's snapshot is held, released during the
/// recovery, and installed: the served rows include the late insert and exclude the late
/// delete. Replaying real inserts for an unchanged in-snapshot row and the deleted row neither
/// duplicates nor resurrects an entry. Success installs before returning; a second publish
/// changes nothing.
#[test]
fn late_notification_survives_recovery_install() {
    for sidecar in [false, true] {
        let case = format!("sidecar={sidecar}");
        let rig = Rig::new(sidecar);
        let base = rig.publish_base();
        let windowed = rig.owe_publication(6, &base);
        let generation = rig.store.serving_generation(MODEL).expect("serving generation");
        let before = rig.durable_state();
        // chunk-1 is in the snapshot and unchanged; this is its real insert notification.
        let duplicate = rig
            .foreign
            .gate
            .accepted()
            .into_iter()
            .rev()
            .find(|change| item_of(change) == Some("chunk-1"))
            .expect("chunk-1 was notified");

        let deleted_insert = rig.foreign.gate.accepted().into_iter().rev()
            .find(|change| item_of(change) == Some("chunk-2"))
            .expect("the late-deleted row was notified");
        let fired = Arc::new(AtomicBool::new(false));
        let hook_fired = fired.clone();
        rig.foreign.gate.hold();
        rig.foreign.arm_after_next(Box::new(move |foreign: &ForeignCommitStorage| -> StorageResult<()> {
            hook_fired.store(true, Ordering::SeqCst);
            foreign.commit_rows(foreign_rows(LATE, LATE_SEED, generation))?;
            foreign.transaction(IsolationLevel::Serializable, &mut |txn| {
                txn.row_store().delete(VECTORS, &persistence_kit::StoragePredicate::Eq(
                    Column::new(VECTORS, "item_id"), TypedValue::Text("chunk-2".into()),
                ))?;
                Ok(())
            })?;
            assert_eq!(
                foreign.gate.held_items(),
                vec![LATE.to_string(), "chunk-2".to_string()],
                "the late insert and delete must be held until released"
            );
            foreign.gate.release();
            foreign.gate.redeliver(duplicate);
            foreign.gate.redeliver(deleted_insert);
            Ok(())
        }));

        rig.store.publish_resident_index().expect("recovery publish");
        assert!(fired.load(Ordering::SeqCst), "{case}: the late commit must land after the recovery's snapshot read");
        assert!(
            rig.foreign.gate.subscriptions() > 0,
            "{case}: recovery must subscribe to PersistenceKit's vectors notifications"
        );
        assert_eq!(rig.foreign.gate.duplicates(), 2, "{case}: both real insert notifications must be replayed");

        let mut expected = windowed;
        expected.remove("chunk-2");
        expected.insert(LATE.to_string(), LATE_SEED);
        expect_serves(&rig.store, &expected, &case);
        rig.store.publish_resident_index().expect("second publish");
        expect_serves(&rig.store, &expected, &case);

        let (vectors, registry) = rig.durable_state();
        assert!(!vectors.iter().any(|row| text_of(row, "item_id") == "chunk-2"),
            "{case}: the late delete must be durable");
        let without_late: Vec<Row> = vectors.into_iter().filter(|row| text_of(row, "item_id") != LATE).collect();
        let (before_vectors, before_registry) = before;
        let untouched: Vec<Row> = before_vectors.into_iter()
            .filter(|row| text_of(row, "item_id") != "chunk-2").collect();
        assert_eq!(
            (without_late, registry),
            (untouched, before_registry),
            "{case}: only the late insert and delete may change durable state"
        );
    }
}

/// A foreign commit that lands inside a delete is delivered as the commit's own notification.
/// The hook runs after the delete's transaction has committed, before the delete returns. The
/// delete then makes no further write and no publish. The next query drains the notification
/// and serves the foreign row, and serves nothing the delete removed.
#[test]
fn notification_during_delete_installs_without_another_publish() {
    let rig = Rig::new(true);
    let base = rig.publish_base();
    let generation = rig.store.serving_generation(MODEL).expect("serving generation");
    let fired = Arc::new(AtomicBool::new(false));
    let hook_fired = fired.clone();
    rig.foreign.arm_after_next(Box::new(move |foreign: &ForeignCommitStorage| -> StorageResult<()> {
        hook_fired.store(true, Ordering::SeqCst);
        foreign.commit_rows(foreign_rows(LATE, LATE_SEED, generation))
    }));

    rig.store
        .delete_vectors(&[VectorExactKey::new("chunk-2", 0, MODEL)])
        .expect("delete");
    assert!(fired.load(Ordering::SeqCst), "the foreign commit must land inside the delete");

    let durable_after_delete = rig.durable_state();
    let sidecar_after_delete = rig.store.sidecar_write_count();
    let mut expected = base;
    expected.remove("chunk-2");
    expected.insert(LATE.to_string(), LATE_SEED);
    expect_serves(&rig.store, &expected, "notification during delete");
    assert_eq!(
        rig.durable_state(),
        durable_after_delete,
        "the query must write no durable row"
    );
    assert_eq!(
        rig.store.sidecar_write_count(),
        sidecar_after_delete,
        "the query must not publish the resident index"
    );
}
