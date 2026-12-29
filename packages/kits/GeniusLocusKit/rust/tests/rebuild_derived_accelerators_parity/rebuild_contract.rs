// codechi:test zit
// The S-79 rebuild contract: stale and quiesced handles and a closed registered
// worker are refused, and the bare in-memory branch installs a deterministic tier.

use genius_locus_kit::{EstateCoordinator, VerbDispatchError};
use std::sync::Arc;

use super::support::{open_bare, open_stored, NOW_MS};

// A handle the coordinator does not hold, and a handle whose estate was closed,
// both fail with EstateNotOpen before any rebuild work runs.
#[test]
fn rebuild_stale_handle_is_not_open() {
    // Never registered with this coordinator: the handle comes from another one.
    let (_donor, foreign) = open_stored();
    let mut coord = EstateCoordinator::new();
    let err = coord.rebuild_derived_accelerators(&foreign, NOW_MS).unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::EstateNotOpen { .. }),
        "unregistered handle: got {err:?}"
    );

    // Registered, then closed.
    let (mut closing, h) = open_stored();
    closing.close(&h).expect("close");
    let err = closing.rebuild_derived_accelerators(&h, NOW_MS).unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::EstateNotOpen { .. }),
        "closed handle: got {err:?}"
    );
}

// A closed but still-registered worker refuses the rebuild with EstateNotOpen
// naming the handle, not the cancel reason; twin of closedRegisteredWorkerRaisesEstateNotOpen.
#[test]
fn closed_registered_worker_raises_estate_not_open() {
    let (mut coord, h) = open_stored();
    let worker = coord.matrix_refresh_owner_for_test(&h).expect("matrix refresh owner");
    worker.close();
    assert!(Arc::ptr_eq(&worker, &coord.matrix_refresh_owner_for_test(&h).unwrap()));

    assert_eq!(
        coord.rebuild_derived_accelerators(&h, NOW_MS),
        Err(VerbDispatchError::EstateNotOpen { estate_uuid: h.estate_uuid }),
    );
}

// A quiesced estate (via the public `drain`) refuses the rebuild with
// EstateQuiesced and installs no tier.
#[test]
fn rebuild_quiesced_is_quiesced() {
    let (mut coord, h) = open_stored();
    coord.drain(&h).expect("drain");
    let err = coord.rebuild_derived_accelerators(&h, NOW_MS).unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::EstateQuiesced { .. }),
        "quiesced rebuild: got {err:?}"
    );
    assert!(coord.matrix_tier(&h).is_none(), "refused rebuild installs no tier");
}

// The bare in-memory branch installs a tier stamped with the rebuild clock that
// counts the filed drawers, and two rebuilds at the same clock install equal tiers.
#[test]
fn rebuild_bare_in_memory_installs_tier_deterministic() {
    let (mut coord, h) = open_bare();
    assert!(coord.matrix_tier(&h).is_none(), "no tier before rebuild");

    coord.rebuild_derived_accelerators(&h, NOW_MS).expect("first rebuild");
    let first = coord.matrix_tier(&h).expect("tier installed by rebuild");
    assert_eq!(first.decayed_as_of_ms, NOW_MS, "decay clock is the rebuild clock");
    assert_eq!(first.live_row_count, 3, "tier counts the three filed drawers");

    coord.rebuild_derived_accelerators(&h, NOW_MS).expect("second rebuild");
    let second = coord.matrix_tier(&h).expect("tier after second rebuild");
    assert_eq!(*first, *second, "same clock and same drawers give equal tiers");
}
