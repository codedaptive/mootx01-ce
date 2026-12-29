//! A shared-handle write that races a resident recovery: committed and
//! mirrored after the recovery's first snapshot read, it is installed exactly
//! once and served, on the four sidecar and window cases.
//!
//! Integration group (decision 281): the racing write runs on a real second
//! thread (`std::thread::spawn` inside the snapshot hook) against the shared
//! store while the recovery is in flight, so it is not a unit test. Its rig is
//! tests/integration/support/shared_resident_rig.rs. R-14 twin:
//! `racingWriteSurvivesRecovery` in
//! Tests/Integration/SynapseKitIntegrationTests/SharedResidentRecoveryIntegrationTests.swift.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use persistence_kit::error::StorageResult;
use persistence_kit::observer::StorageEvent;
use synapsekit::engine::payload::VectorPayload;
use synapsekit::VectorRecordKey;

use crate::support::shared_resident_rig::{
    engram, expect_serves, item_of, rows_in, text_of, ForeignCommitStorage, Rig, FILED_AT, MODEL,
    RACING, RACING_SEED, VECTORS, VECTOR_ORDER,
};

/// Commit and finish a shared-handle write after recovery's first snapshot read, before
/// its hook returns. Hold all notifications so recovery must retry on the writer's revision
/// change. Inspect the installed array at return, before releasing notifications or searching,
/// so neither a later mirror nor a notification drain can hide a stale snapshot install.
// Keep the large window at 257 positions, above INCREMENTAL_PUBLISH_LIMIT (256).
#[test]
fn racing_write_survives_recovery() {
    // 256 new positions + one replacement exceed INCREMENTAL_PUBLISH_LIMIT (256).
    // A sidecar failure occurs at flush, before branch selection.
    for (sidecar, rows) in [(false, 6), (false, 256), (true, 6), (true, 256)] {
        let case = format!("sidecar={sidecar} rows={rows}");
        let rig = Rig::new(sidecar);
        rig.foreign.gate.hold();
        let base = rig.publish_base();
        let mut expected = rig.owe_publication(rows, &base);
        let transactions_before = rig.foreign.committed_transactions.load(Ordering::SeqCst);

        let committed_in_hook = Arc::new(AtomicBool::new(false));
        let hook_committed = committed_in_hook.clone();
        let weak = Arc::downgrade(&rig.store);
        rig.foreign.arm_after_next(Box::new(move |foreign: &ForeignCommitStorage| -> StorageResult<()> {
            let store = weak.upgrade().expect("the store outlives the publish");
            // The snapshot transaction has released PK's gate and hot state. Ordinary
            // single-row writes take no publication lock, so the whole mirror can finish here.
            std::thread::spawn(move || {
                store.add_payload(
                    RACING, 0, &VectorPayload::from_engram(&engram(RACING_SEED)),
                    MODEL, "1.0.0", FILED_AT,
                )
            }).join().expect("racing thread").expect("racing add_payload");
            assert!(
                foreign.gate.accepted().iter().any(|change|
                    item_of(change) == Some(RACING) && change.event == StorageEvent::Insert),
                "PersistenceKit must report the racing commit before the snapshot hook returns"
            );
            assert!(
                foreign.gate.held_items().iter().any(|item| item == RACING),
                "the racing notification must remain held until the installed array is checked"
            );
            hook_committed.store(true, Ordering::SeqCst);
            Ok(())
        }));

        rig.store.publish_resident_index().expect("recovery publish");
        let snapshot = rig.store.resident_snapshot_for_testing();
        assert!(
            committed_in_hook.load(Ordering::SeqCst),
            "{case}: the racing commit and mirror must finish inside the snapshot hook"
        );
        // With every notification held, only recovery's snapshot reads use transactions.
        assert!(
            rig.foreign.committed_transactions.load(Ordering::SeqCst) - transactions_before >= 2,
            "{case}: recovery must retry its committed snapshot after the shared write"
        );
        expected.insert(RACING.to_string(), RACING_SEED);
        let mut installed: Vec<_> = (0..snapshot.count)
            .filter(|&i| !snapshot.is_tombstoned(i))
            .map(|i| (snapshot.keys[i].clone(), snapshot.vector_bytes(i).to_vec()))
            .collect();
        installed.sort_by(|a, b| a.0.cmp(&b.0));
        let wanted: Vec<_> = expected.iter().map(|(item, index)| (
            VectorRecordKey::new(item.clone(), 0, MODEL.to_string(), "1.0.0".to_string()),
            VectorPayload::from_engram(&engram(*index)).bytes,
        )).collect();
        assert_eq!(
            installed, wanted,
            "{case}: publish must return with every committed key and payload installed exactly once"
        );

        rig.foreign.gate.release();
        expect_serves(&rig.store, &expected, &case);
        let durable = rows_in(&rig.storage, VECTORS, VECTOR_ORDER);
        assert!(
            durable.iter().any(|row| text_of(row, "item_id") == RACING),
            "{case}: the racing write must be committed"
        );
    }
}
