// codechi:test rit
use super::*;

// ── S-251 prelimit and reader gates: the direct hybrid, dense and keyword readers ─

/// S-251 prelimit, keyword and vector lanes: with forty covered chunks ranking above one valid
/// unaffected chunk and a limit of 1, the direct hybrid recall returns no covered chunk and keeps
/// the valid unaffected hit. The candidate pool is max(4 * limit, 32), so the flood exceeds it.
#[test]
fn s251_direct_hybrid_prelimit_keeps_the_valid_unaffected_hit() {
    let _guard = shared_lock();
    let b = Device::open("s251-direct-hybrid");
    b.corpus.ingest_batch(&covered_flood_items()).expect("ingest the covered flood");
    b.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("B ingests T");
    let before = direct_recall_with(&b.corpus, &direct_handles(&b.storage, &b.corpus), 1)
        .expect("direct hybrid recall before the erasure");
    assert!(before.iter().any(|hit| hit.chunk.source_id == SOURCE_S), "precondition: the covered flood ranks first");

    b.deliver_erasures(expunged_elsewhere("s251-direct-hybrid-erasure", SOURCE_S, T_EXPUNGE));
    let after = direct_recall_with(&b.corpus, &direct_handles(&b.storage, &b.corpus), 1)
        .expect("direct hybrid recall after the erasure");
    assert!(
        after.iter().all(|hit| hit.chunk.source_id != SOURCE_S),
        "the direct hybrid recall returns no covered chunk (S-251 item 3)"
    );
    assert!(
        after.iter().any(|hit| hit.chunk.source_id == SOURCE_T),
        "the valid unaffected hit survives the candidate pool"
    );
}

/// S-251 dense prelimit, nearest: the float nearest lane keeps the valid unaffected hit when six
/// covered chunks rank above it and the overfetch is 4 * limit.
#[test]
fn s251_float_nearest_prelimit_keeps_the_valid_unaffected_hit() {
    let _guard = shared_lock();
    let b = Device::open_float("s251-float-prelimit-nearest");
    let flood: Vec<(String, String, i64)> =
        (0..6).map(|n| (format!("zebrafish zebrafish covered note {n}."), SOURCE_S.to_string(), T_INGEST)).collect();
    b.corpus.ingest_batch(&flood).expect("ingest the covered flood");
    b.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("B ingests T");
    let before = b.corpus.float_nearest_per_signal(WORD, 1);
    assert!(float_sources(&before).contains(&SOURCE_S.to_string()), "precondition: the covered flood is nearest");

    b.deliver_erasures(expunged_elsewhere("s251-float-prelimit-nearest-erasure", SOURCE_S, T_EXPUNGE));
    let after = b.corpus.float_nearest_per_signal(WORD, 1);
    assert!(
        !float_sources(&after).contains(&SOURCE_S.to_string()),
        "the float nearest lane returns no covered source (S-251 item 3)"
    );
    assert!(float_sources(&after).contains(&SOURCE_T.to_string()), "the valid unaffected hit survives the overfetch");
}

/// S-251 dense prelimit, farthest: the covered flood has cosine 0 to the query, the unaffected
/// chunk has a small positive cosine, so the flood is the farthest set above it.
#[test]
fn s251_float_farthest_prelimit_keeps_the_valid_unaffected_hit() {
    let _guard = shared_lock();
    let b = Device::open_float("s251-float-prelimit-farthest");
    let flood: Vec<(String, String, i64)> =
        (0..6).map(|n| (format!("orchard growers prune apple trees note {n}."), SOURCE_S.to_string(), T_INGEST)).collect();
    b.corpus.ingest_batch(&flood).expect("ingest the covered flood");
    b.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("B ingests T");
    let before = b.corpus.float_farthest_per_signal(WORD, 1);
    assert!(float_sources(&before).contains(&SOURCE_S.to_string()), "precondition: the covered flood is farthest");

    b.deliver_erasures(expunged_elsewhere("s251-float-prelimit-farthest-erasure", SOURCE_S, T_EXPUNGE));
    let after = b.corpus.float_farthest_per_signal(WORD, 1);
    assert!(
        !float_sources(&after).contains(&SOURCE_S.to_string()),
        "the float farthest lane returns no covered source (S-251 item 3)"
    );
    assert!(float_sources(&after).contains(&SOURCE_T.to_string()), "the valid unaffected hit survives the overfetch");
}

/// S-251 fail closed: the fallible BM25 reader rejects an unreadable held erasure.
/// It must not return a covered ranking or silently convert corruption into an empty result.
#[test]
fn s251_failed_check_fails_closed_and_returns_no_covered_hit() {
    let _guard = shared_lock();
    let b = Device::open("s251-unreadable");
    b.corpus.ingest(TEXT_S_DENSE, SOURCE_S, T_INGEST).expect("B ingests S");
    let unreadable = BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
        ("source_id".to_string(), TypedValue::Text(SOURCE_S.into())),
        ("physical_time".to_string(), TypedValue::Text("unreadable".into())),
        ("logical_count".to_string(), TypedValue::Int(0)),
        ("node_id".to_string(), TypedValue::Int(1)),
    ]);
    b.storage
        .row_store()
        .upsert("corpus_erasures", unreadable, &["id".to_string()])
        .expect("hold an erasure row whose stamp cannot be read");

    let hits = b.corpus.bm25_top_k_by_source(WORD, 10);
    assert!(matches!(hits, Err(CorpusKitError::DecodingFailure(_))), "an unreadable held erasure is an error, never a ranking (S-251 item 2): {hits:?}");
}
