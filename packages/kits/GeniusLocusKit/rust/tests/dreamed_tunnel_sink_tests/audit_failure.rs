// codechi:test rit
//! Twin of Swift `DreamedTunnelAuditFailureTests`.

use std::sync::atomic::Ordering;

use genius_locus_kit::VerbDispatchError;
use genius_locus_kit::verbs::lexicon::VerbError;
use uuid::Uuid;

use super::support::{NOW, audit_count, drawer, gated, open_refusing_audit, pair};

#[test]
fn audit_failure_on_create_leaves_no_tunnel() {
    let (coordinator, handle, armed) = open_refusing_audit();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    let audit_before = audit_count(&coordinator, &handle);
    armed.store(true, Ordering::SeqCst);

    let result = coordinator.write_dreamed_tunnels(&handle, &[gated(&a, &b, Uuid::new_v4())], 10, "dreaming-daemon", NOW);

    assert!(matches!(result, Err(VerbDispatchError::Verb(VerbError::UnderlyingStorageFailure { ref verb, class: persistence_kit::StorageErrorClass::BackendUnavailable, .. })) if verb == "writeDreamedTunnels"));
    assert!(pair(&coordinator, &handle, &a, &b).is_empty(), "audit refusal must roll back the tunnel");
    assert_eq!(audit_count(&coordinator, &handle), audit_before);
}

#[test]
fn audit_failure_on_revive_keeps_retired_bit() {
    let (coordinator, handle, armed) = open_refusing_audit();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    let id = Uuid::new_v4();
    coordinator.write_dreamed_tunnels(&handle, &[gated(&a, &b, id)], 10, "dreaming-daemon", NOW).expect("create");
    coordinator.retire_tunnel(&handle, &pair(&coordinator, &handle, &a, &b)[0].id, "dreaming-daemon", NOW / 1_000).expect("retire");
    let before = pair(&coordinator, &handle, &a, &b).remove(0);
    assert!(before.is_retired());
    let audit_before = audit_count(&coordinator, &handle);
    armed.store(true, Ordering::SeqCst);

    let result = coordinator.write_dreamed_tunnels(&handle, &[gated(&b, &a, Uuid::new_v4())], 10, "dreaming-daemon", NOW + 60_000);

    assert!(matches!(result, Err(VerbDispatchError::Verb(VerbError::UnderlyingStorageFailure { ref verb, class: persistence_kit::StorageErrorClass::BackendUnavailable, .. })) if verb == "writeDreamedTunnels"));
    let after = pair(&coordinator, &handle, &a, &b).remove(0);
    assert!(after.is_retired(), "audit refusal must roll back the revival");
    assert_eq!((after.adjective_bitmap, after.operational_bitmap, after.provenance_bitmap),
               (before.adjective_bitmap, before.operational_bitmap, before.provenance_bitmap));
    assert_eq!(audit_count(&coordinator, &handle), audit_before);
}
