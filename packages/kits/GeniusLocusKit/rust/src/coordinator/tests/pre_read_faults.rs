// codechi:test rit
//! Fail-closed pre-read in `expunge` and `withdraw_kg_fact` under an injected storage fault.
use super::*;
use super::support::*;

// ── Fail-closed pre-read tests ──────────────────
//
// These tests prove that a thrown read error in the pre-read step of
// `expunge` and `withdraw_kg_fact` surfaces with its storage class through `remap` (fail-
// closed), rather than being swallowed or conflated with the absent-row path.
//
// Mechanism: `FaultingStorage` (from persistence-kit's `test-support` module)
// wraps the real `InMemoryStorage` and injects `StorageError::BackendUnavailable`
// into `query` calls for the target table. `InMemoryDrawerStore::with_dyn_storage`
// (gated on `feature = "test-seams"`) accepts `Arc<dyn Storage>` so the
// faulting wrapper can be threaded through.

/// Open a fresh estate backed by a `FaultingStorage` that targets `target_table`.
///
/// Returns the coordinator, estate handle, and the `FaultCell` the test holds
/// to arm/disarm the fault. The cell is disarmed at open time so setup writes
/// (capture, add_kg_fact) succeed normally.
#[cfg(feature = "test-seams")]
pub(super) fn open_one_with_faulting_storage(
    target_table: &str,
) -> (EstateCoordinator, EstateHandle, persistence_kit::test_support::FaultCell) {
    use persistence_kit::inmemory::InMemoryStorage;
    use persistence_kit::test_support::{FaultCell, FaultingStorage};
    use std::sync::Arc as StdArc;

    let estate_id = uuid::Uuid::new_v4();
    // Construct the real storage then immediately wrap it in the faulting
    // decorator. The fault cell is disarmed: all open/migrate calls forward.
    let inner: StdArc<dyn persistence_kit::storage::Storage> =
        StdArc::new(InMemoryStorage::with_estate(estate_id));
    let cell = FaultCell::for_table(target_table);
    let faulting: StdArc<dyn persistence_kit::storage::Storage> =
        StdArc::new(FaultingStorage::new(inner, cell.clone()));

    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_dyn_storage(faulting, NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    (coord, handle, cell)
}

/// expunge: a storage read error in the pre-read step surfaces as
/// `VerbError::UnderlyingStorageFailure` and does not swallow the injected
/// error or conflate it with the absent-row path.
///
/// Scenario:
///   1. Seed a drawer (fault disarmed — writes succeed).
///   2. Arm the fault on the "drawers" table.
///   3. Call `expunge` — the pre-read queries "drawers" and throws.
///   4. Assert: error shape is `UnderlyingStorageFailure`, reason names the
///      injected string, reason does NOT contain the absent-row marker.
///   5. Disarm, query directly — the drawer survives intact.
#[test]
#[cfg(feature = "test-seams")]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn expunge_pre_read_storage_fault_closes_fail() {
    let (coord, h, cell) = open_one_with_faulting_storage("drawers");

    // Step 1 — seed a drawer; fault is disarmed so the insert succeeds.
    let frame = cap_frame("drawer for expunge fail-closed pre-read test");
    let stored = coord.capture(&h, frame, NOW).expect("capture");
    let row_id = stored.id.clone();

    // Step 2 — arm the fault.
    cell.arm(persistence_kit::error::StorageError::BackendUnavailable {
        reason: "INJECTED_FAULT".to_string(),
    });

    // Step 3 — call expunge; the pre-read queries "drawers" → fault fires.
    let err = coord
        .expunge(&h, &row_id, "fault-probe", true, NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
        .expect_err("storage fault must propagate as an error");

    // Step 4 — assert error identity.
    match &err {
        VerbDispatchError::Verb(VerbError::UnderlyingStorageFailure { verb, class, reason }) => {
            assert_eq!(*class, persistence_kit::StorageErrorClass::BackendUnavailable);
            assert_eq!(verb, "expunge", "verb must be 'expunge'");
            assert!(
                reason.contains("INJECTED_FAULT"),
                "reason must name the injected error, got: {reason}"
            );
            assert!(
                !reason.contains("DrawerNotFound"),
                "fault error must not look like an absent-row error, got: {reason}"
            );
        }
        other => panic!("unexpected error shape: {other:?}"),
    }

    // Step 5 — disarm, verify the drawer survived unchanged.
    cell.disarm();
    let estate = coord.registry.get(&h).expect("estate in registry");
    let drawers = estate.all_drawers().expect("all_drawers");
    let drawer_after = drawers.iter().find(|d| d.id == row_id);
    assert!(drawer_after.is_some(), "drawer must survive the fault-aborted expunge");
    assert_ne!(
        drawer_after.unwrap().state(),
        locus_kit::adjectives::State::Tombstoned,
        "drawer must not be tombstoned after fault-aborted expunge"
    );
}

/// withdraw_kg_fact: a storage read error in the pre-read step surfaces as
/// `VerbError::UnderlyingStorageFailure` and does not swallow the injected
/// error or conflate it with the absent-fact path.
///
/// Scenario:
///   1. Seed a drawer and a KGFact (fault disarmed — writes succeed).
///   2. Arm the fault on the "kg_facts" table.
///   3. Call `withdraw_kg_fact` — the pre-read queries "kg_facts" and throws.
///   4. Assert: error shape is `UnderlyingStorageFailure`, reason names the
///      injected string, reason does NOT contain the absent-fact marker.
///   5. Disarm, query directly — the fact survives active.
#[test]
#[cfg(feature = "test-seams")]
fn withdraw_kg_fact_pre_read_storage_fault_closes_fail() {
    let (coord, h, cell) = open_one_with_faulting_storage("kg_facts");

    // Step 1 — seed a drawer and a KGFact; fault is disarmed.
    let frame = cap_frame("source drawer for withdraw_kg_fact fail-closed pre-read test");
    let source = coord.capture(&h, frame, NOW).expect("capture source drawer");
    let fact = coord
        .add_kg_fact(&h, "PreReadSubject", "hasProperty", "PreReadObject", &source.id, NOW)
        .expect("add_kg_fact");
    let fact_id = fact.id.clone();

    // Step 2 — arm the fault on kg_facts.
    cell.arm(persistence_kit::error::StorageError::BackendUnavailable {
        reason: "INJECTED_FAULT".to_string(),
    });

    // Step 3 — call withdraw_kg_fact; the pre-read queries "kg_facts" → fault fires.
    let err = coord
        .withdraw_kg_fact(&h, &fact_id, "fault-probe", None, NOW)
        .expect_err("storage fault must propagate as an error");

    // Step 4 — assert error identity.
    match &err {
        VerbDispatchError::Verb(VerbError::UnderlyingStorageFailure { verb, class, reason }) => {
            assert_eq!(*class, persistence_kit::StorageErrorClass::BackendUnavailable);
            assert_eq!(verb, "retireKGFact", "verb must be 'retireKGFact'");
            assert!(
                reason.contains("INJECTED_FAULT"),
                "reason must name the injected error, got: {reason}"
            );
            assert!(
                !reason.contains("InvalidContent"),
                "fault error must not look like an absent-fact error, got: {reason}"
            );
        }
        other => panic!("unexpected error shape: {other:?}"),
    }

    // Step 5 — disarm, verify the fact survived active.
    cell.disarm();
    let estate = coord.registry.get(&h).expect("estate in registry");
    let all_facts = estate
        .all_kg_facts_including_retired()
        .expect("all_kg_facts_including_retired");
    let fact_after = all_facts.iter().find(|f| f.id == fact_id);
    assert!(fact_after.is_some(), "fact must survive the fault-aborted withdraw");
    assert_eq!(
        fact_after.unwrap().state(),
        locus_kit::adjectives::State::Active,
        "fact must remain Active after fault-aborted withdraw"
    );
}
