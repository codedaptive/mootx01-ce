// codechi:test rit
//! Twin of the first test of Swift `EstateCloseCompletenessTests`.

use std::sync::Arc;

use genius_locus_kit::{DrainStatus, EstateCoordinator};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;

use super::support::{open_over, seed_debt, StubProducer, NOW};

#[test]
fn reopen_does_not_resurrect_the_subject_producer() {
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = open_over(&mut coord, Arc::clone(&store));
    seed_debt(&coord, &handle, 3);

    // Register the rider; the lane goes live for this open.
    coord
        .register_subject_producer(&handle, Arc::new(StubProducer))
        .expect("register must succeed");
    assert_eq!(
        coord.subject_producer_pipeline(&handle).as_deref(),
        Some("close-completeness-stub-v1"),
        "precondition: the rider must be registered before close"
    );

    coord.close(&handle).expect("close must succeed");

    // Reopen the SAME store into the SAME coordinator. The handle is equal
    // across reopens by design — that stability is load-bearing and is NOT
    // what the close path changes.
    let reopened = open_over(&mut coord, store);
    assert_eq!(
        reopened, handle,
        "precondition for the whole finding: handles are equal across reopens"
    );

    // The rider must be gone. Pre-fix this returned Some(...).
    assert_eq!(
        coord.subject_producer_pipeline(&reopened),
        None,
        "close must not leave a subject producer resolvable on the reopened handle"
    );

    // The sweep refuses rather than handing drawer content to a producer the
    // caller never re-registered.
    assert!(
        coord.subject_backfill_sweep(&reopened, 10, NOW).is_err(),
        "sweep must refuse on a reopened estate with no re-registered rider"
    );

    // And the drain lane is dark again (barrier safety: the benchmarker gates
    // unknown lanes, so a lane rendering as live is itself the damage).
    let drains = coord.drain_statuses_at(&reopened, NOW).expect("drain_statuses");
    assert!(
        !drains.iter().any(|d| d.name == DrainStatus::SUBJECT_BACKFILL_NAME),
        "subject_backfill lane must be dark on the reopened handle: {drains:?}"
    );
}
