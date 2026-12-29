// codechi:test rit
use corpus_kit::basis_store::{BasisStore, PersistedBasis};
use corpus_kit_providers::ScopedLsaIndex;
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::faulting_storage::{FaultingStorage, READ_FAULT};
use super::support::*;

// ── T8: estate reclaim ─────────────────────────────────────────────────────

/// T8. `reclaim_estate_lsa` finds the `lsa-v1` orphan and publishes the orphan's
/// generation G, not G + 1. The published generation is read from the
/// VectorStore that published it; T15 reads the registry row the reclaim keeps.
#[test]
fn t8_reclaim_ends_estate_orphan() {
    let (config, _scratch) = scratch_configuration();

    let (storage, vectors) = open(&config);
    // A legacy lsa-v1 basis row, so the reclaim has work to do.
    BasisStore::new(storage.clone())
        .upsert(&PersistedBasis {
            model_id: LEGACY_MODEL_ID.to_string(),
            model_version: MODEL_VERSION.to_string(),
            basis: vec![1, 2, 3, 4],
            trained_at_secs: NOW_MILLIS / 1000,
            trained_chunk_count: 0,
        })
        .expect("seed legacy lsa-v1 basis");
    let orphan = seed_orphan(&vectors, LEGACY_MODEL_ID);
    assert_eq!(orphan, 1, "setup: a model with no serving generation has its orphan at 1");
    drop(vectors);
    drop(storage);

    let (storage, vectors) = open(&config);
    let index = ScopedLsaIndex::new(storage.clone(), vectors.clone());
    index.reclaim_estate_lsa().expect("estate reclaim completes");

    let building = vectors
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(LEGACY_MODEL_ID),
        "B-30: the estate reclaim ends the lsa-v1 building shadow it owns; building = {building:?}"
    );
    assert_eq!(
        vectors
            .serving_generation(LEGACY_MODEL_ID)
            .expect("serving generation of the reclaimed model"),
        orphan,
        "B-30: a completed estate reclaim that found the orphan at G publishes G, not G + 1"
    );
    assert_eq!(
        BasisStore::new(storage.clone()).trained_chunk_count(LEGACY_MODEL_ID, MODEL_VERSION).unwrap(),
        None,
        "the reclaim clears the lsa-v1 basis metadata row"
    );
}

/// T20. A failed metadata delete must not leave metadata without basis parts.
/// Swift twin: t20EstateReclaimMetaDeleteFailurePreservesBasis.
#[test]
fn t20_estate_reclaim_meta_delete_failure_preserves_basis() {
    let (config, _scratch) = scratch_configuration();
    let (storage, vectors) = open(&config);
    BasisStore::new(storage.clone())
        .upsert(&PersistedBasis {
            model_id: LEGACY_MODEL_ID.to_string(),
            model_version: MODEL_VERSION.to_string(),
            basis: vec![1, 2, 3, 4],
            trained_at_secs: NOW_MILLIS / 1000,
            trained_chunk_count: 0,
        })
        .expect("seed legacy lsa-v1 basis");
    seed_orphan(&vectors, LEGACY_MODEL_ID);
    drop(vectors);
    drop(storage);

    let (storage, vectors) = open(&config);
    let meta = "corpus_provider_basis_meta";
    let basis = "corpus_provider_basis";
    let meta_predicate = StoragePredicate::Eq(Column::new(meta, "model_id"), TypedValue::Text("lsa-v1".into()));
    let basis_predicate = StoragePredicate::Eq(Column::new(basis, "model_id"), TypedValue::Text("lsa-v1".into()));
    assert!(storage.row_store().count(meta, Some(&meta_predicate)).unwrap() > 0);
    assert!(storage.row_store().count(basis, Some(&basis_predicate)).unwrap() > 0);
    let faulting: Arc<dyn Storage> = Arc::new(FaultingStorage {
        inner: storage.clone(),
        armed: Arc::new(AtomicBool::new(false)),
        delete_fault_table: Some(meta),
    });
    let result = ScopedLsaIndex::new(faulting, vectors).reclaim_estate_lsa();
    assert!(result.is_err(), "the metadata delete fault fails the reclaim");
    let meta_rows = storage.row_store().count(meta, Some(&meta_predicate)).unwrap();
    let basis_rows = storage.row_store().count(basis, Some(&basis_predicate)).unwrap();
    assert!(!(meta_rows > 0 && basis_rows == 0), "metadata must not survive without basis parts");
}

// ── T13: estate reclaim read failure ───────────────────────────────────────

/// T13. `reclaim_estate_lsa` finds the `lsa-v1` orphan first, then a fault on
/// `corpus_provider_basis_meta` tests the reclaim-work read. The reclaim owns
/// the orphan from the moment it found it, so the
/// failure must end the shadow and return the original error: a read that fails
/// outside the settled path would leave `lsa-v1` building (B-30).
/// Swift twin: ShadowReclaimGuardProviderTests.t13EstateReclaimReadFailureAbandonsTheLsaV1Orphan.
#[test]
fn t13_estate_reclaim_read_failure_abandons_the_lsa_v1_orphan() {
    let (config, _scratch) = scratch_configuration();

    let (storage, vectors) = open(&config);
    BasisStore::new(storage.clone())
        .upsert(&PersistedBasis {
            model_id: LEGACY_MODEL_ID.to_string(),
            model_version: MODEL_VERSION.to_string(),
            basis: vec![1, 2, 3, 4],
            trained_at_secs: NOW_MILLIS / 1000,
            trained_chunk_count: 0,
        })
        .expect("seed legacy lsa-v1 basis");
    let orphan = seed_orphan(&vectors, LEGACY_MODEL_ID);
    assert_eq!(orphan, 1, "setup: a model with no serving generation has its orphan at 1");
    drop(vectors);
    drop(storage);

    // The restart. The fault is armed only after setup, so the seeds above and
    // the migrations in `open` ran on a healthy store.
    let (storage, vectors) = open(&config);
    let armed = Arc::new(AtomicBool::new(false));
    let faulting: Arc<dyn Storage> = Arc::new(FaultingStorage {
        inner: storage.clone(),
        armed: Arc::clone(&armed),
        delete_fault_table: None,
    });
    let index = ScopedLsaIndex::new(faulting, vectors.clone());
    assert!(
        vectors
            .building_shadow_generations()
            .expect("list building shadows")
            .contains_key(LEGACY_MODEL_ID),
        "setup: the lsa-v1 orphan survives the restart as a building shadow"
    );
    armed.store(true, Ordering::SeqCst);

    let result = index.reclaim_estate_lsa();
    armed.store(false, Ordering::SeqCst);

    let error = result.expect_err("a failing basis metadata read fails the reclaim");
    assert!(
        error.contains(READ_FAULT),
        "B-30: the caller receives the original read error; error = {error:?}"
    );
    let building = vectors
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(LEGACY_MODEL_ID),
        "B-30: a reclaim whose read fails after it found the orphan ends that shadow; \
         building = {building:?}"
    );
}

// ── T14: estate reclaim with nothing to reclaim ────────────────────────────

/// T14. With no `lsa-v1` provider row, no serving `lsa-v1` vectors and no building
/// shadow, the reclaim has nothing to do: it returns Ok, begins no shadow and
/// writes no registry row.
#[test]
fn t14_estate_reclaim_with_nothing_to_reclaim_begins_no_shadow() {
    let (config, _scratch) = scratch_configuration();
    let (storage, vectors) = open(&config);

    let index = ScopedLsaIndex::new(storage.clone(), vectors.clone());
    index.reclaim_estate_lsa().expect("a reclaim with nothing to do returns Ok");

    let building = vectors
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(LEGACY_MODEL_ID),
        "B-30: a reclaim with nothing to do begins no lsa-v1 shadow; building = {building:?}"
    );
    let registry = storage
        .row_store()
        .query(
            "vector_generations",
            Some(&StoragePredicate::Eq(
                Column::new("vector_generations", "model_id"),
                TypedValue::Text(LEGACY_MODEL_ID.to_string()),
            )),
            &[],
            None,
            None,
        )
        .expect("query vector_generations");
    assert!(
        registry.is_empty(),
        "a reclaim with nothing to do writes no lsa-v1 registry row; rows = {registry:?}"
    );
}
