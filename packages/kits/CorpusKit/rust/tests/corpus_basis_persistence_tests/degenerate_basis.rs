// codechi:test rit
// Past 150 lines: the two LSA degenerate-basis cases (§8 ingest does not produce one, §9 reindex recovers one), each ingesting and checking a 20-document corpus.
use super::*;

// ── §8 per-doc ingest non-degeneracy ──
// These helpers and tests construct LsaProvider; gated on `lsa`.

/// Fails if per-document ingest produces a degenerate basis.
///
/// Per-doc ingest that trains the LSA basis on the FIRST document only gives a
/// rank-1 SVD: all subsequent documents fold onto this 1-doc basis,
/// collapsing all query vectors to the same direction.
///
/// Growth retrains fire at 2× corpus doublings until the corpus
/// reaches the stability threshold (50 chunks). With 20 docs the final auto-train
/// covers 16 of them, giving a richer vocabulary and non-degenerate semantic
/// directions.
///
/// Degenerate-basis signal: "dog bark fetch animal" are all OOV in a 1-car-doc
/// float_nearest returns UnavailableNoVocabHit. With growth retrains,
/// those terms are in-vocabulary and animal docs rank in the top results.
#[test]
fn per_doc_ingest_produces_non_degenerate_basis() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = fresh_lsa_corpus(storage_at(&path));

    // Ingest all 20 docs ONE AT A TIME (the impatient path).
    // 10 car docs first, then 10 animal docs — deliberately ordering so
    // the first-ingest train fires on a car doc, creating the degenerate
    // state that the per-document path produces.
    for i in 1..=10 {
        let doc = lsa_car_doc(i);
        corpus
            .ingest(&doc, &format!("car-{i}"), NOW_MILLIS + i as i64 * 1000)
            .expect("ingest car doc");
    }
    for i in 1..=10 {
        let doc = lsa_animal_doc(i);
        corpus
            .ingest(&doc, &format!("animal-{i}"), NOW_MILLIS + (10 + i) as i64 * 1000)
            .expect("ingest animal doc");
    }

    // Degenerate-basis signal: an animal query is OOV when only car
    // vocabulary is in the 1-doc trained basis. The growth-retrain
    // path trains on 16+ docs before this query runs, so animal terms are
    // in-vocabulary.
    let outcome = corpus.float_nearest("dog bark fetch animal", 5);
    match outcome {
        FloatLaneOutcome::Hits(ref hits) => {
            // Non-degenerate: animal terms are in-vocabulary and results returned.
            // Assert at least one animal doc ranks in the top 5.
            let has_animal = hits
                .iter()
                .take(5)
                .any(|(item_id, _)| item_id.starts_with("animal-"));
            assert!(
                has_animal,
                "animal query must retrieve an animal doc from a non-degenerate 20-doc LSA basis; \
                 top-5 item_ids: {:?}",
                hits.iter().take(5).map(|(id, _)| id).collect::<Vec<_>>()
            );
        }
        other => {
            // UnavailableNoVocabHit or any dark outcome: basis is degenerate.
            // This is the regression we're catching.
            panic!(
                "animal query returned dark outcome {:?} — basis is degenerate (trained on too \
                 few docs). Expected Hits from a non-degenerate 20-doc basis.",
                other
            );
        }
    }
}

// ── §9 reindex recovers a deliberately-degenerate basis ──

/// Flow:
///   1. Ingest 20 docs via ingest_batch (the first-basis bootstrap trains on the full corpus).
///   2. Overwrite the BasisStore with a 1-doc-trained "degenerate" LSA blob.
///   3. Reopen the corpus — it loads the degenerate basis from BasisStore.
///   4. Confirm degenerate state: animal query is dark (car-only vocabulary).
///   5. Call corpus.reindex(now) — must retrain on all 20 docs.
///   6. Confirm recovery: trained_chunk_count == 20 and animal query returns Hits.
#[test]
fn reindex_recovers_degenerate_lsa_basis() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();

    let all_docs: Vec<(String, String)> = (1..=10)
        .map(|i| (lsa_car_doc(i), format!("car-{i}")))
        .chain((1..=10).map(|i| (lsa_animal_doc(i), format!("animal-{i}"))))
        .collect();

    // Phase 1: ingest all 20 docs via ingest_batch (the first-basis bootstrap trains on full corpus).
    {
        let s1 = storage_at(&path);
        let corpus = fresh_lsa_corpus(s1.clone());
        let items: Vec<(String, String, i64)> = all_docs
            .iter()
            .enumerate()
            .map(|(i, (text, id))| (text.clone(), id.clone(), NOW_MILLIS + i as i64 * 1000))
            .collect();
        corpus.ingest_batch(&items).expect("ingest_batch");

        let store = BasisStore::new(s1);
        let good_basis = store
            .load("lsa-v1", "1.1.0")
            .expect("load")
            .expect("basis must exist after ingest_batch");
        assert_eq!(
            good_basis.trained_chunk_count,
            all_docs.len(),
            "ingest_batch must train on the full 20-doc corpus"
        );
    }

    // Phase 2: inject a degenerate (1-doc-trained) basis blob into BasisStore.
    let degraded_blob = {
        let mut p = LsaProvider::default_new();
        // Train on the FIRST doc only → car-only vocabulary, rank-1 SVD.
        p.train(&all_docs[0].0);
        p.finalize();
        p.serialize_basis()
    };
    let s2 = basis_storage_at(&path);
    let basis_store2 = BasisStore::new(s2);
    basis_store2
        .upsert(&PersistedBasis {
            model_id: "lsa-v1".to_string(),
            model_version: "1.1.0".to_string(),
            basis: degraded_blob,
            trained_at_secs: NOW_MILLIS / 1000,
            trained_chunk_count: 1,
        })
        .expect("upsert degenerate basis");

    // Phase 3: reopen the corpus — resolveProvider loads the degenerate basis.
    let s3 = storage_at(&path);
    let corpus3 = fresh_lsa_corpus(s3.clone());

    // Phase 4: confirm the degenerate state.
    // "dog bark fetch animal" should be all-OOV in the car-only vocabulary.
    let before = corpus3.float_nearest("dog bark fetch animal", 5);
    let is_dark = matches!(
        before,
        FloatLaneOutcome::UnavailableNoVocabHit
            | FloatLaneOutcome::UnavailableProviderOptOut
            | FloatLaneOutcome::UnavailableNoFloatRows
    );
    assert!(
        is_dark,
        "animal query must be dark before reindex — degenerate 1-doc basis has no animal vocabulary; got {:?}",
        before
    );

    // Phase 5: reindex retrains on the full corpus.
    corpus3
        .reindex(NOW_MILLIS + 100_000)
        .expect("reindex must succeed");

    // Phase 6: verify recovery — basis now trained on all 20 docs.
    let basis_store3 = BasisStore::new(s3);
    let reindexed = basis_store3
        .load("lsa-v1", "1.1.0")
        .expect("load")
        .expect("basis must exist after reindex");
    assert_eq!(
        reindexed.trained_chunk_count,
        all_docs.len(),
        "reindex must retrain on the full corpus (all 20 docs)"
    );

    // Animal query must now return Hits — vocabulary restored by full retrain.
    // The key assertion is that the query is no longer dark (OOV) — the full
    // 20-doc vocabulary is now in the basis. Semantic ranking quality within
    // the Hits is a secondary concern that depends on LSA rank/corpus size
    // and is not the focus of this regression test.
    let after = corpus3.float_nearest("dog bark fetch animal", 5);
    assert!(
        matches!(after, FloatLaneOutcome::Hits(_)),
        "animal query must return Hits after reindex — vocabulary must be restored. Got: {:?}",
        after
    );
}
