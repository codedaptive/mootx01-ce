// codechi:test rit
use corpus_kit::basis_store::{BasisStore, PersistedBasis};
use corpus_kit::provider_coverage_store::CorpusProviderCoverageStore;
use corpus_kit_providers::ScopedLsaIndex;
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use std::sync::Arc;
use synapsekit::VectorPayload;

use super::support::*;

// ── T15-T19: what the estate reclaim treats as something to reclaim ────────

/// Write a legacy `lsa-v1` basis row, so the reclaim has work to do.
fn seed_legacy_basis(storage: &Arc<dyn Storage>) {
    BasisStore::new(storage.clone())
        .upsert(&PersistedBasis {
            model_id: LEGACY_MODEL_ID.to_string(),
            model_version: MODEL_VERSION.to_string(),
            basis: vec![1, 2, 3, 4],
            trained_at_secs: NOW_MILLIS / 1000,
            trained_chunk_count: 0,
        })
        .expect("seed legacy lsa-v1 basis");
}

/// The number of `vectors` rows stored for `lsa-v1` at `generation`.
fn legacy_vector_rows_at(storage: &dyn Storage, generation: i64) -> usize {
    storage
        .row_store()
        .count(
            "vectors",
            Some(&StoragePredicate::And(vec![
                StoragePredicate::Eq(
                    Column::new("vectors", "model_id"),
                    TypedValue::Text(LEGACY_MODEL_ID.to_string()),
                ),
                StoragePredicate::Eq(
                    Column::new("vectors", "generation"),
                    TypedValue::Int(generation),
                ),
            ])),
        )
        .expect("count lsa-v1 vector rows")
}

/// T15. The reclaim keeps the `lsa-v1` registry row, the only record of the
/// highest number issued for the model. Before the reclaim the model has a
/// published generation and an abandoned one; the reclaim publishes a third.
/// After a reopen, storage serves the reclaim's generation and the next begin
/// issues a number above all three.
#[test]
fn t15_reclaim_then_begin_issues_above_every_earlier_number() {
    let (config, _scratch) = scratch_configuration();

    let (storage, vectors) = open(&config);
    seed_legacy_basis(&storage);
    let published = seed_orphan(&vectors, LEGACY_MODEL_ID);
    vectors
        .publish_shadow_generation(&[LEGACY_MODEL_ID])
        .expect("setup: publish the first lsa-v1 generation");
    let abandoned = seed_orphan(&vectors, LEGACY_MODEL_ID);
    vectors
        .abandon_shadow_generation(&[LEGACY_MODEL_ID])
        .expect("setup: abandon the second lsa-v1 generation");
    ScopedLsaIndex::new(storage.clone(), vectors.clone())
        .reclaim_estate_lsa()
        .expect("estate reclaim completes");
    let reclaimed = vectors
        .serving_generation(LEGACY_MODEL_ID)
        .expect("serving generation the reclaim published");
    let issued = [published, abandoned, reclaimed];
    drop(vectors);
    drop(storage);

    let (storage, vectors) = open(&config);
    let next = seed_orphan(&vectors, LEGACY_MODEL_ID);
    assert!(
        issued.iter().all(|&number| next > number),
        "S-288: a begin after the reclaim issues a number above every number issued before; \
         next = {next}, issued = {issued:?}"
    );
    assert_eq!(
        serving_generation(storage.as_ref(), LEGACY_MODEL_ID),
        reclaimed,
        "S-288: the reclaim keeps the lsa-v1 registry row, serving the generation it published"
    );
}

/// T16. A reclaim after a completed one finds no building shadow, no provider row
/// and no serving vectors, so it begins nothing and issues no number. After a
/// reopen, storage still serves the first reclaim's generation P and the next
/// begin issues P + 1.
#[test]
fn t16_repeat_reclaim_issues_no_number() {
    let (config, _scratch) = scratch_configuration();

    let (storage, vectors) = open(&config);
    seed_legacy_basis(&storage);
    ScopedLsaIndex::new(storage.clone(), vectors.clone())
        .reclaim_estate_lsa()
        .expect("first estate reclaim completes");
    let first = vectors
        .serving_generation(LEGACY_MODEL_ID)
        .expect("serving generation the first reclaim published");
    drop(vectors);
    drop(storage);

    let (storage, vectors) = open(&config);
    ScopedLsaIndex::new(storage.clone(), vectors.clone())
        .reclaim_estate_lsa()
        .expect("repeat estate reclaim completes");
    drop(vectors);
    drop(storage);

    let (storage, vectors) = open(&config);
    let building = vectors
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(LEGACY_MODEL_ID),
        "B-30: a repeat reclaim leaves no lsa-v1 shadow building; building = {building:?}"
    );
    assert_eq!(
        seed_orphan(&vectors, LEGACY_MODEL_ID),
        first + 1,
        "S-288: a repeat reclaim issues no number, so the next begin issues P + 1 (P = {first})"
    );
    assert_eq!(
        serving_generation(storage.as_ref(), LEGACY_MODEL_ID),
        first,
        "S-288: a repeat reclaim leaves the serving generation at P"
    );
}

/// T17. A leftover `lsa-v1` row in a provider table other than the basis table,
/// with no basis row and no registry row, is something to reclaim: the reclaim
/// deletes it.
#[test]
fn t17_leftover_provider_row_is_reclaimed() {
    let (config, _scratch) = scratch_configuration();
    let (storage, vectors) = open(&config);
    let coverage = CorpusProviderCoverageStore::new(storage.clone());
    coverage
        .mark_covered(
            &[(GHOST_CONTENT.to_string(), LEGACY_MODEL_ID.to_string(), "leftover-digest".to_string())],
            NOW_MILLIS,
        )
        .expect("seed leftover lsa-v1 coverage row");

    ScopedLsaIndex::new(storage.clone(), vectors.clone())
        .reclaim_estate_lsa()
        .expect("estate reclaim completes");

    let remaining = coverage.coverage_for(GHOST_CONTENT).expect("read coverage rows");
    assert!(
        !remaining.contains_key(LEGACY_MODEL_ID),
        "a leftover lsa-v1 coverage row is reclaimed; coverage = {remaining:?}"
    );
}

/// T18. An `lsa-v1` building shadow with no provider row is something to reclaim:
/// the reclaim ends it and publishes its generation G.
#[test]
fn t18_orphan_with_no_provider_rows_is_ended() {
    let (config, _scratch) = scratch_configuration();

    let (storage, vectors) = open(&config);
    let orphan = seed_orphan(&vectors, LEGACY_MODEL_ID);
    drop(vectors);
    drop(storage);

    let (storage, vectors) = open(&config);
    ScopedLsaIndex::new(storage.clone(), vectors.clone())
        .reclaim_estate_lsa()
        .expect("estate reclaim completes");

    let building = vectors
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(LEGACY_MODEL_ID),
        "B-30: the reclaim ends an lsa-v1 orphan with no provider rows; building = {building:?}"
    );
    assert_eq!(
        vectors
            .serving_generation(LEGACY_MODEL_ID)
            .expect("serving generation of the reclaimed model"),
        orphan,
        "B-30: the reclaim publishes the orphan's generation G"
    );
}

/// T19. `lsa-v1` vectors at the serving generation S with no provider row are
/// something to reclaim: the reclaim publishes a generation above S that holds
/// no `lsa-v1` vector row.
#[test]
fn t19_serving_vectors_with_no_provider_row_are_reclaimed() {
    let (config, _scratch) = scratch_configuration();

    let (storage, vectors) = open(&config);
    let serving = seed_orphan(&vectors, LEGACY_MODEL_ID);
    vectors
        .add_payload(
            GHOST_CONTENT,
            0,
            &VectorPayload::from_f32(&[0.25, 0.5, 0.75, 1.0]),
            LEGACY_MODEL_ID,
            MODEL_VERSION,
            NOW_MILLIS,
        )
        .expect("setup: write an lsa-v1 vector into the shadow");
    vectors
        .publish_shadow_generation(&[LEGACY_MODEL_ID])
        .expect("setup: publish the lsa-v1 generation");
    drop(vectors);
    drop(storage);

    let (storage, vectors) = open(&config);
    assert_eq!(
        legacy_vector_rows_at(storage.as_ref(), serving),
        1,
        "setup: one lsa-v1 vector row at the serving generation S = {serving}"
    );
    ScopedLsaIndex::new(storage.clone(), vectors.clone())
        .reclaim_estate_lsa()
        .expect("estate reclaim completes");

    let reclaimed = vectors
        .serving_generation(LEGACY_MODEL_ID)
        .expect("serving generation of the reclaimed model");
    assert!(
        reclaimed > serving,
        "serving lsa-v1 vectors are reclaimed under a new generation; S = {serving}, \
         serving after = {reclaimed}"
    );
    assert_eq!(
        legacy_vector_rows_at(storage.as_ref(), reclaimed),
        0,
        "the reclaim leaves no lsa-v1 vector row at its serving generation {reclaimed}"
    );
}
