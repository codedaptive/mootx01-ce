// codechi:test zit
use super::*;

#[test]
fn bounded_reindex_refuses_cap_plus_one_and_retains_serving_generation() {
    let (storage, _guard) = make_scratch_storage();
    let source = FaultSource::new();
    for index in 1..=3 { source.put(&format!("bounded-{index}"), &format!("bounded corpus row {index}")); }
    let engine = make_ri_engine(storage.clone(), source.clone());
    engine.reindex(NOW_MILLIS).expect("initial reindex");
    let before = serving_generation(storage.as_ref(), RI_MODEL_ID);
    let report = engine.reindex_with_budget(
        NOW_MILLIS, &RetrainingBudget::new(2, 30, None)).expect("bounded report");
    assert!(report.completed_model_ids.is_empty());
    assert_eq!(*source.last_requested_limit.lock().unwrap(), Some(3));
    assert_eq!(serving_generation(storage.as_ref(), RI_MODEL_ID), before);
    assert_eq!(vector_row_count(storage.as_ref(), RI_MODEL_ID), 3 * LANES_PER_ITEM);
}

// ── generation advance + pending-reclaim accumulation ──────────────────

/// Two consecutive reindex passes on a corpus with a trainable RI slot:
///
/// Pass 1 (first reindex): the engine has no persisted basis yet, so
/// index_content skips RI vectors. reindex trains the basis (force=true),
/// opens a shadow at gen 1, writes 6 rows (3 items × 2 lanes: binary +
/// float), and publishes. Result: serving_gen=1, 6 serving rows.
///
/// Pass 2 (second reindex): basis is persisted. reindex opens a shadow at
/// gen 2, writes 6 new rows, and publishes. The 6 gen-1 rows are marked
/// pending-reclaim. Total rows = 12.
#[test]
fn c1_two_reindex_passes_advance_generation_and_leave_reclaim_rows() {
    let (storage, _guard) = make_scratch_storage();
    let source = FaultSource::new();
    source.put("item-1", "the quick brown fox jumped over the lazy dog");
    source.put("item-2", "machine learning and natural language processing");
    source.put("item-3", "cats and dogs are common household pets");

    let engine = make_ri_engine(Arc::clone(&storage), Arc::clone(&source));

    // ── Pass 1: first shadow swap — trains basis, writes gen-1 vectors ──
    engine.reindex(NOW_MILLIS).expect("pass 1 reindex");

    let gen1 = serving_generation(&*storage, RI_MODEL_ID);
    assert_eq!(
        gen1,
        Some(1),
        "c1 pass1: serving_generation must be 1 after first reindex (shadow gen 1 published)"
    );

    // In standalone mode the RI slot writes a binary row (vector_index=0) per
    // item, plus a float row (vector_index=1) from the whole-record float lane. No prior gen-0 RI rows existed (index_content skips untrained
    // slots), so every row is serving gen-1 with nothing pending-reclaim.
    let rows1 = vector_row_count(&*storage, RI_MODEL_ID);
    assert_eq!(
        rows1,
        3 * LANES_PER_ITEM,
        "c1 pass1: gen-1 serving rows ({LANES_PER_ITEM} lane(s) × 3 items); no prior RI rows to pend-reclaim"
    );

    // ── Pass 2: second shadow swap — gen-1 rows become pending-reclaim ──
    engine.reindex(NOW_MILLIS).expect("pass 2 reindex");

    let gen2 = serving_generation(&*storage, RI_MODEL_ID);
    assert_eq!(gen2, Some(2), "c1 pass2: serving_generation must be 2 after second reindex");

    // gen-1 rows marked pending-reclaim + gen-2 serving rows = twice pass 1.
    let rows2 = vector_row_count(&*storage, RI_MODEL_ID);
    assert_eq!(
        rows2,
        6 * LANES_PER_ITEM,
        "c1 pass2: total rows — gen-1 pending-reclaim + gen-2 serving"
    );
}

// ── BM25 recall stable across reindex ──────────────────────────────────

/// BM25 lexical recall is unaffected by the shadow swap. The same keyword
/// query before and after reindex must return the same item set. The swap
/// replaces vector representations only — the inverted index is rebuilt from
/// the same text, so BM25 coverage is unchanged.
#[test]
fn c2_bm25_recall_unchanged_after_reindex() {
    let (storage, _guard) = make_scratch_storage();
    let source = FaultSource::new();
    source.put("recall-a", "the quick brown fox jumps over");
    source.put("recall-b", "lazy dog and sunshine in the yard");
    source.put("recall-c", "birds fly high in the morning sky");

    let engine = make_ri_engine(Arc::clone(&storage), Arc::clone(&source));

    // Index each item before reindex — populates BM25 inverted index.
    engine.index_content("recall-a", NOW_MILLIS).expect("index recall-a");
    engine.index_content("recall-b", NOW_MILLIS).expect("index recall-b");
    engine.index_content("recall-c", NOW_MILLIS).expect("index recall-c");

    // Recall before reindex: BM25 is populated by index_content.
    let before: Vec<String> = engine
        .bm25_top_k_by_source("fox", 10)
        .expect("keyword recall")
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert!(
        before.contains(&"recall-a".to_string()),
        "c2: 'fox' must find recall-a before reindex (BM25 in place)"
    );

    // Run the shadow swap.
    engine.reindex(NOW_MILLIS).expect("reindex");

    // Recall after reindex — BM25 is rebuilt from the same text; must find the
    // same items.
    let after: Vec<String> = engine
        .bm25_top_k_by_source("fox", 10)
        .expect("keyword recall")
        .into_iter()
        .map(|(id, _)| id)
        .collect();

    let before_set: std::collections::HashSet<_> = before.into_iter().collect();
    let after_set: std::collections::HashSet<_> = after.into_iter().collect();
    assert_eq!(
        after_set, before_set,
        "c2: BM25 recall set must be identical before and after the shadow swap reindex"
    );
}
