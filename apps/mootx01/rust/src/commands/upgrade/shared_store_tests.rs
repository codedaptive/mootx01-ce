// codechi:test rit
use super::{reclaim_vector_rows, RETIRED_DENSE_FAMILY_MODEL_IDS};
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use std::sync::Arc;
use synapsekit::engine::payload::VectorPayload;
use synapsekit::{FloatMetric, VectorStore};

mod support;
use support::*;

/// T2: `reclaim_vector_rows` resolves its vector store through the one-store
/// registry (`VectorStore::shared_for`), with no sidecar.
///
/// Setup: the vector schema is open on the storage and its one live store is
/// held with a sidecar at `<tmpdir>/other.vec`. One ppmi-v1 row is seeded
/// through that held store. The reclaim then runs over the same storage with
/// the shipped retired-family set.
///
/// Proves: the reclaim is refused with the registry's
/// `StoreConfigurationMismatch` (the error text carries that variant name),
/// and the refusal comes before any deletion: the ppmi-v1 row is still stored.
///
/// What it guards: a reclaim that built its own store would not see the held
/// store's sidecar, would run its deletes, and would return `Ok`. The `Err`
/// and the surviving row rule that out.
#[test]
fn reclaim_refuses_a_storage_whose_live_store_has_another_sidecar() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).expect("open vector schema");
    let sidecar_dir = tempfile::tempdir().expect("sidecar tempdir");
    // Bound for the whole test: the registry holds only a weak handle, so the
    // live store must outlive the reclaim call for the lookup to see it.
    let held = VectorStore::shared_for(Arc::clone(&storage), Some(sidecar_dir.path().join("other.vec")))
        .expect("hold the store opened with a sidecar");
    held.add_payload("drawer-a", 1, &VectorPayload::from_f32(&[0.0, 0.0, 1.0, 0.0]), "ppmi-v1", "1.1.0", FILED_AT)
        .expect("seed a ppmi-v1 row");

    let result = reclaim_vector_rows(Arc::clone(&storage), &RETIRED_DENSE_FAMILY_MODEL_IDS);

    let message = match result {
        Err(message) => message,
        Ok(counts) => panic!(
            "the reclaim must refuse a storage whose live store has another sidecar, but it returned Ok({counts:?})"
        ),
    };
    assert!(
        message.to_string().contains("StoreConfigurationMismatch"),
        "the reclaim must refuse with the registry mismatch; got: {message}"
    );
    let super::StepCause::Owner { cause, .. } = &message else { panic!("registry cause erased") };
    assert!(matches!(cause.as_ref().as_any().downcast_ref::<synapsekit::SynapseKitError>(),
        Some(synapsekit::SynapseKitError::StoreConfigurationMismatch(_))));
    let survivors = surviving_model_ids(&storage);
    assert!(
        survivors.iter().any(|id| id == "ppmi-v1"),
        "a refused reclaim deletes nothing; rows left: {survivors:?}"
    );
}

/// T3: the reclaim runs on the storage's held store (positive case).
///
/// Setup: the vector schema is open on the storage and its one store is held
/// with no sidecar. One lsa-v1 row and one ppmi-v1 row are seeded through
/// that held store. Before the reclaim, a ppmi-v1 query through the held
/// store returns the seeded row from its in-memory float index. The reclaim
/// then runs over the same storage with `ppmi-v1` as the retired set.
///
/// Asserts: the reclaim succeeds over the held store (no mismatch, since
/// neither side names a sidecar), retires exactly the ppmi-v1 row, leaves the
/// live lsa-v1 row in place, and leaves the registry mapping the storage to
/// the held store. After the reclaim, the same ppmi-v1 query through the held
/// store returns no ppmi-v1 hit. The held store drops a retired model's float
/// index when the reclaim runs on it, so that last assertion holds only when
/// the reclaim ran on the held store and not on a second store built over the
/// same storage.
#[test]
fn reclaim_accepts_the_held_store_and_retires_only_the_retired_row() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).expect("open vector schema");
    // Bound for the whole test, for the same weak-handle reason as T2.
    let held = VectorStore::shared_for(Arc::clone(&storage), None).expect("hold the store with no sidecar");
    held.add_payload("drawer-a", 1, &VectorPayload::from_f32(&[1.0, 0.0, 0.0, 0.0]), "lsa-v1", "1.1.0", FILED_AT)
        .expect("seed a lsa-v1 row");
    held.add_payload("drawer-a", 1, &VectorPayload::from_f32(&[0.0, 0.0, 1.0, 0.0]), "ppmi-v1", "1.1.0", FILED_AT)
        .expect("seed a ppmi-v1 row");
    let ppmi_probe: [f32; 4] = [0.0, 0.0, 1.0, 0.0];
    let before = held
        .find_nearest_float(&ppmi_probe, "ppmi-v1", 5, FloatMetric::Cosine)
        .expect("query ppmi-v1 through the held store before the reclaim");
    assert!(
        before.iter().any(|m| m.item_id == "drawer-a" && m.model_id == "ppmi-v1"),
        "the held store must serve the seeded ppmi-v1 row from memory before the reclaim; hits: {before:?}"
    );

    let (retired, _non_serving, _reclaimed_bytes) =
        reclaim_vector_rows(Arc::clone(&storage), &["ppmi-v1"]).expect("the reclaim accepts the held store");
    assert_eq!(retired, 1, "only the ppmi-v1 row is retired");

    let survivors = surviving_model_ids(&storage);
    assert_eq!(
        survivors.iter().filter(|id| *id == "lsa-v1").count(),
        1,
        "the live lsa-v1 row survives the reclaim; rows left: {survivors:?}"
    );
    assert!(
        !survivors.iter().any(|id| id == "ppmi-v1"),
        "the ppmi-v1 row is gone; rows left: {survivors:?}"
    );

    let after = VectorStore::shared_for(Arc::clone(&storage), None).expect("lookup after the reclaim");
    assert!(
        Arc::ptr_eq(&held, &after),
        "the registry still maps the storage to the held store after the reclaim"
    );

    let served = held
        .find_nearest_float(&ppmi_probe, "ppmi-v1", 5, FloatMetric::Cosine)
        .expect("query ppmi-v1 through the held store after the reclaim");
    assert!(
        !served.iter().any(|m| m.model_id == "ppmi-v1"),
        "the held store still serves ppmi-v1 from memory after the reclaim; the reclaim did not run on the held store; hits: {served:?}"
    );
}
