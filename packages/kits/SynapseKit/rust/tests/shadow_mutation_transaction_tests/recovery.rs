// codechi:test rit
//! Recovery around a boundary: replayed notifications change nothing, and a
//! recovery holding its permit keeps a boundary from committing between its
//! read and its install. The two commit-worker tests, which wait on the real
//! worker and the clock, are in
//! tests/integration/shadow_mutation_worker_tests.rs.

use super::*;

/// After held notifications are released and the resident index is published, replaying the
/// session's notifications leaves the peak and served rows unchanged.
#[test]
fn late_notification_after_boundary_is_idempotent() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.publish_base(OTHER_MODEL, "base", 1_800, 2);
        rig.begin(MODEL);
        // Hold shadow receipts so they do not give the subscribed worker row-read work before the boundary.
        rig.gate.hold();
        rig.add(&inputs(MODEL, "shadow", 1_810, 2));
        boundary(&rig.store, |rows| {
            rig.store.add_payloads_into(&inputs(MODEL, "late-shadow", 1_820, 1), rows)?;
            rig.store.add_payloads_into(&inputs(OTHER_MODEL, "late-serving", 1_830, 1), rows)
        })
        .expect("boundary commits");
        // Deliver the held notifications after commit before taking the replay baseline.
        rig.gate.release();
        rig.store.publish_resident_index().expect("resident publish");
        let (peak, served) = (rig.store.peak_shadow_storage_bytes(MODEL), rig.served(OTHER_MODEL));
        assert_eq!(peak, binary_bytes(3), "{}", rig.case("session bytes counted once"));
        let session: Vec<TableChange> = rig
            .gate
            .accepted()
            .into_iter()
            .filter(|change| {
                matches!(change.values.as_ref().and_then(|v| v.get("item_id")),
                    Some(TypedValue::Text(item)) if item.starts_with("late-"))
            })
            .collect();
        assert_eq!(session.len(), 2, "{}", rig.case("the session's two notifications"));
        for _ in 0..2 {
            for change in &session {
                rig.gate.redeliver(change.clone());
            }
        }
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), peak, "{}", rig.case("peak after replay"));
        assert_eq!(rig.served(OTHER_MODEL), served, "{}", rig.case("served after replay"));
        rig.store.publish_resident_index().expect("resident publish after replay");
        assert_eq!(rig.served(OTHER_MODEL), served, "{}", rig.case("served after republish"));
    }
}

/// A recovery that has read its committed snapshot still holds its permit, so a boundary
/// cannot commit between that read and its install: the boundary started there is refused
/// busy with its body not invoked. The recovery installs its own (current) snapshot, and a
/// boundary committed afterwards is served by the next resident publish.
#[test]
fn stale_revision_install_after_boundary_is_discarded() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.publish_base(MODEL, "base", 1_900, 2);
        rig.gate.hold();
        boundary(&rig.store, |rows| rig.store.add_payloads_into(&inputs(MODEL, "owed", 1_910, 1), rows))
            .expect("boundary commits");
        let attempt: Slot<(Result<(), SynapseKitError>, bool)> = Slot::default();
        let (store, hook_slot) = (rig.store.clone(), attempt.clone());
        rig.tap.arm_after_commit(Box::new(move || {
            let invoked = AtomicBool::new(false);
            let result = store.with_shadow_mutation_transaction(
                |_: &Arc<dyn RowStore>| -> Result<(), SynapseKitError> {
                    invoked.store(true, Ordering::SeqCst);
                    Ok(())
                },
                |error| error,
            );
            put(&hook_slot, (result, invoked.load(Ordering::SeqCst)));
        }));
        rig.store.publish_resident_index().expect("recovery publish");
        let (result, invoked) = taken(&attempt).expect("the hook ran after the recovery read");
        assert!(matches!(result, Err(SynapseKitError::StoreUnavailable(_))), "{}: {result:?}", rig.case("busy"));
        assert!(!invoked, "{}", rig.case("body not invoked"));
        assert_eq!(rig.top(MODEL, 1_910), Some(("owed-0".to_string(), 0, 0)), "{}", rig.case("recovered row"));
        boundary(&rig.store, |rows| rig.store.add_payloads_into(&inputs(MODEL, "later", 1_920, 1), rows))
            .expect("boundary commits");
        rig.store.publish_resident_index().expect("resident publish");
        assert_eq!(rig.top(MODEL, 1_920), Some(("later-0".to_string(), 0, 0)), "{}", rig.case("later row"));
        assert_eq!(rig.top(MODEL, 1_910), Some(("owed-0".to_string(), 0, 0)), "{}", rig.case("owed row kept"));
    }
}
