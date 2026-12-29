// codechi:test rit
//! Recovery owed by publication, by payload kind: caller staging of a nonbinary
//! replacement that rolls back changes nothing and is never published; the next
//! publish serves the committed binary payload.

use super::*;

/// A nonbinary replacement of the pending binary position, staged in a caller transaction that
/// rolls back, changes nothing before that transaction ends: the resident array and the sidecar
/// count are read inside the transaction, right after staging, and no publication has run. The
/// rollback emits no notification. The next publish serves the committed binary payload, and a
/// later committed transaction still reaches the resident index through its notification.
#[test]
fn caller_staging_nonbinary_replacement_does_not_publish() {
    for sidecar in [false, true] {
        for payload in nonbinary_payloads() {
            let case = format!("sidecar={sidecar} kind={:?}", payload.kind);
            let rig = Rig::new(sidecar);
            let mut expected = rig.publish_base();
            let pending = window_items(0);
            rig.store.begin_deferred_index().expect("begin window");
            rig.store.add_payloads(&inputs(MODEL, &pending)).expect("stage pending binary position");
            expected.extend(pending);

            let durable_before = rig.durable_state();
            let resident_before = resident_state(&rig.store);
            let sidecar_before = rig.store.sidecar_write_count();
            let mark = rig.foreign.gate.accepted().len();

            let staged = [VectorPayloadInput { payload, ..input(MODEL, "chunk-0", 0) }];
            let outcome = rig.storage.transaction(
                IsolationLevel::ReadCommitted,
                &mut |txn: &dyn StorageTransaction| -> StorageResult<()> {
                    rig.store
                        .add_payloads_into(&staged, &txn.row_store())
                        .expect("stage nonbinary replacement");
                    assert_eq!(
                        resident_state(&rig.store),
                        resident_before,
                        "{case}: staging must not change the resident array"
                    );
                    assert_eq!(
                        rig.store.sidecar_write_count(),
                        sidecar_before,
                        "{case}: staging must not write the sidecar"
                    );
                    Err(StorageError::TransactionConflict {
                        detail: "caller rolled back".to_string(),
                    })
                },
            );
            assert!(outcome.is_err(), "{case}: the caller transaction must roll back");
            assert!(
                rig.foreign.gate.accepted()[mark..].is_empty(),
                "{case}: a rolled-back transaction must emit no notification"
            );

            rig.store.publish_resident_index().expect("publish after rollback");
            assert_eq!(
                rig.durable_state(),
                durable_before,
                "{case}: rollback and publish must not change durable rows"
            );
            expect_serves(&rig.store, &expected, &case);

            let commit_mark = rig.foreign.gate.accepted().len();
            let transactional = transactional_items();
            stage_in_transaction(&rig.storage, &rig.store, &inputs(MODEL, &transactional), true);
            rig.store.publish_resident_index().expect("publish after a later commit");
            let notified: BTreeSet<String> = rig.foreign.gate.accepted()[commit_mark..]
                .iter()
                .filter_map(item_of)
                .map(str::to_string)
                .collect();
            assert_eq!(
                notified,
                names(&transactional),
                "{case}: the later commit must reach the index by its notification"
            );
            expected.extend(transactional);
            expect_serves(&rig.store, &expected, &case);
        }
    }
}
