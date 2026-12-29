// codechi:test zit
use super::*;

// ── §2 reindex persists a basis ──

#[test]
fn reindex_persists_basis() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = fresh_ri_corpus(storage_at(&path));
    for (i, doc) in RI_DOCS.iter().enumerate() {
        corpus
            .ingest(doc, &format!("doc-{i}"), NOW_MILLIS)
            .expect("ingest");
    }
    corpus.reindex(NOW_MILLIS).expect("reindex");

    let store = BasisStore::new(basis_storage_at(&path));
    let loaded = store
        .load("random-indexing-v1", "1.1.0")
        .expect("load")
        .expect("basis row must exist after reindex");
    assert_eq!(loaded.trained_chunk_count, RI_DOCS.len());
}

/// G-5a-RI (standalone): RI reindex records FoldOrderProvenanceUnknown — not
/// DeltaNotFoldSafe.
///
/// The standalone path rejects RI from the counts path because the live
/// accumulator folds counts in ingest-arrival order, while a from-scratch
/// train uses activeChunks() order. RI is float-order-sensitive so these
/// fold orders cannot be proven equal. The reason is fold-order PROVENANCE,
/// not a pending delta (there is no delta in the standalone model).
///
/// After any `ingest()` call the in-memory counts accumulator is non-empty
/// (chunks are folded immediately on ingest). The standalone counts-path probe
/// sees: capable=true (RI supports finalize_from_counts), fold_safe=false
/// (RI's counts_delta_fold_safe() always returns false). fold_safe=false →
/// FoldOrderProvenanceUnknown before any basis-existence check. This fires on
/// both the FIRST reindex (no prior basis) and subsequent reindexes.
///
/// DeltaNotFoldSafe is reserved for the ATTACHED engine path (ContentEngine)
/// where a real pending delta exists and IS the reason for rejection.
#[test]
fn g5a_ri_standalone_reindex_records_fold_order_provenance_unknown() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = fresh_ri_corpus(storage_at(&path));
    for (i, doc) in RI_DOCS.iter().enumerate() {
        corpus
            .ingest(doc, &format!("doc-{i}"), NOW_MILLIS)
            .expect("ingest");
    }

    // First reindex: in-memory counts accumulator is non-empty from ingests.
    // RI fold_safe=false → FoldOrderProvenanceUnknown. Corpus path trains fresh.
    corpus.reindex(NOW_MILLIS).expect("first reindex");
    let decisions = corpus.training_path_decisions();
    assert_eq!(
        decisions.get("random-indexing-v1"),
        Some(&TrainingPathDecision::Corpus(CorpusPathReason::FoldOrderProvenanceUnknown)),
        "first reindex: standalone RI must record FoldOrderProvenanceUnknown (fold_safe=false \
         fires before any basis-existence check once counts accumulator is non-empty)"
    );

    // Second reindex: basis row and healed counts exist from first reindex.
    // RI fold_safe=false → FoldOrderProvenanceUnknown again. NOT DeltaNotFoldSafe.
    corpus.reindex(NOW_MILLIS + 1000).expect("second reindex");
    let decisions = corpus.training_path_decisions();
    assert_eq!(
        decisions.get("random-indexing-v1"),
        Some(&TrainingPathDecision::Corpus(CorpusPathReason::FoldOrderProvenanceUnknown)),
        "second reindex: standalone RI must record FoldOrderProvenanceUnknown (fold-order \
         provenance cannot be proven equal to canonical training order — no pending delta, \
         different from DeltaNotFoldSafe which requires a real delta)"
    );
}

// ── §3 first-ingest auto-train + growth retrain ──

///
/// Three ingests show all three cases of the three-state logic:
///   (1) doc 0 → first-ingest train, trainedChunkCount = 1
///   (2) doc 1 → corpus doubles (2 >= 1 * 2) → growth retrain, count = 2
///   (3) doc 2 → corpus 3 < 2 * 2 = 4 → fold-in, count unchanged
#[test]
fn first_ingest_auto_trains_and_growth_retrains() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = fresh_ri_corpus(storage_at(&path));
    let store = BasisStore::new(basis_storage_at(&path));

    assert!(
        store.load("random-indexing-v1", "1.1.0").expect("load").is_none(),
        "no basis before first ingest"
    );

    // Doc 0: first-ingest auto-train fires, basis trained on 1 chunk.
    corpus.ingest(RI_DOCS[0], "doc-0", NOW_MILLIS).expect("ingest 0");
    let after_first = store
        .load("random-indexing-v1", "1.1.0")
        .expect("load")
        .expect("basis must exist after first ingest");
    assert_eq!(
        after_first.trained_chunk_count, 1,
        "first ingest must auto-train on the 1-chunk corpus"
    );

    // Doc 1: corpus grows to 2 chunks, 2 >= 1 * 2 → growth retrain fires.
    corpus.ingest(RI_DOCS[1], "doc-1", NOW_MILLIS + 1000).expect("ingest 1");
    let after_second = store
        .load("random-indexing-v1", "1.1.0")
        .expect("load")
        .expect("basis must still exist");
    assert_eq!(
        after_second.trained_chunk_count, 2,
        "second ingest must growth-retrain: corpus doubled from 1 to 2 chunks"
    );

    // Doc 2: corpus grows to 3 chunks, 3 < 2 * 2 = 4 → fold-in (no retrain).
    corpus.ingest(RI_DOCS[2], "doc-2", NOW_MILLIS + 2000).expect("ingest 2");
    let after_third = store
        .load("random-indexing-v1", "1.1.0")
        .expect("load")
        .expect("basis must still exist");
    assert_eq!(
        after_third.trained_chunk_count, 2,
        "third ingest must fold-in: corpus 3 < 4 (2 * 2), no retrain yet"
    );
}
