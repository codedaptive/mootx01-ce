// codechi:test rit
use super::*;

// ── S-251: covered hits leave every ranking surface before the limit ─────────

/// S-251 item 3: after an inbound erasure, a covered source is not ranked, so with limit 1 the
/// uncovered source is the only hit.
#[test]
fn s251_covered_hits_do_not_use_up_the_limit() {
    let _guard = shared_lock();
    let b = Device::open("s251-bm25");
    b.corpus.ingest(TEXT_S_DENSE, SOURCE_S, T_INGEST).expect("B ingests S");
    b.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("B ingests T");
    let before = b.corpus.bm25_top_k_by_source(WORD, 1).expect("keyword recall");
    assert_eq!(sources(&before).first().map(String::as_str), Some(SOURCE_S), "precondition: S ranks first");

    b.deliver_erasures(expunged_elsewhere("s251-bm25-erasure", SOURCE_S, T_EXPUNGE));
    let after = b.corpus.bm25_top_k_by_source(WORD, 1).expect("keyword recall");
    assert_eq!(sources(&after), vec![SOURCE_T.to_string()], "the covered source leaves the ranking before the limit");
}

/// S-251 item 3: the hybrid recall returns no covered chunk after an inbound erasure.
/// No Swift twin by name: covered by `s251CoveredChunksLeaveKeywordAndRecallRankingAfterInboundErasure`.
#[test]
fn s251_covered_chunks_leave_recall_ranking_after_inbound_erasure() {
    let _guard = shared_lock();
    let b = Device::open("s251-recall");
    b.corpus.ingest(TEXT_S_DENSE, SOURCE_S, T_INGEST).expect("B ingests S");
    b.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("B ingests T");
    let before = b.corpus.recall(WORD, 10, T_INGEST).expect("recall before the erasure");
    assert!(before.iter().any(|hit| hit.chunk.source_id == SOURCE_S), "precondition: S is recalled");

    b.deliver_erasures(expunged_elsewhere("s251-recall-erasure", SOURCE_S, T_EXPUNGE));
    let after = b.corpus.recall(WORD, 10, T_LATER).expect("recall after the erasure");
    assert!(
        after.iter().all(|hit| hit.chunk.source_id != SOURCE_S),
        "no covered chunk is recalled after the erasure (S-251 item 3)"
    );
}

/// S-251 item 3: the float nearest lane returns no covered source after an inbound erasure.
/// No Swift twin by name: covered by `s251FloatNearestAndFarthestDropCoveredChunksAfterInboundErasure`.
#[test]
fn s251_covered_chunks_leave_float_nearest_ranking() {
    let _guard = shared_lock();
    let b = Device::open_float("s251-float-nearest");
    b.corpus.ingest(TEXT_S_DENSE, SOURCE_S, T_INGEST).expect("B ingests S");
    b.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("B ingests T");
    let before = b.corpus.float_nearest_per_signal(WORD, 10);
    assert!(float_sources(&before).contains(&SOURCE_S.to_string()), "precondition: S is a float hit");

    b.deliver_erasures(expunged_elsewhere("s251-float-nearest-erasure", SOURCE_S, T_EXPUNGE));
    let after = b.corpus.float_nearest_per_signal(WORD, 10);
    assert!(
        !float_sources(&after).contains(&SOURCE_S.to_string()),
        "the float nearest lane returns no covered source (S-251 item 3)"
    );
}

/// S-251 item 3: the float farthest lane returns no covered source after an inbound erasure.
/// No Swift twin by name: covered by `s251FloatNearestAndFarthestDropCoveredChunksAfterInboundErasure`.
#[test]
fn s251_covered_chunks_leave_float_farthest_ranking() {
    let _guard = shared_lock();
    let b = Device::open_float("s251-float-farthest");
    b.corpus.ingest(TEXT_S_DENSE, SOURCE_S, T_INGEST).expect("B ingests S");
    b.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("B ingests T");
    let before = b.corpus.float_farthest_per_signal(WORD, 10);
    assert!(float_sources(&before).contains(&SOURCE_S.to_string()), "precondition: S is a farthest float hit");

    b.deliver_erasures(expunged_elsewhere("s251-float-farthest-erasure", SOURCE_S, T_EXPUNGE));
    let after = b.corpus.float_farthest_per_signal(WORD, 10);
    assert!(
        !float_sources(&after).contains(&SOURCE_S.to_string()),
        "the float farthest lane returns no covered source (S-251 item 3)"
    );
}

/// S-251 item 4: a reindex after the erasure does not put a covered source back into the float
/// lane.
#[test]
fn s251_reindex_never_embeds_a_covered_chunk() {
    let _guard = shared_lock();
    let b = Device::open_float("s251-reindex");
    b.corpus.ingest(TEXT_S_DENSE, SOURCE_S, T_INGEST).expect("B ingests S");
    b.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("B ingests T");
    let before = b.corpus.float_nearest_per_signal(WORD, 10);
    assert!(float_sources(&before).contains(&SOURCE_S.to_string()), "precondition: S is a float hit");
    b.deliver_erasures(expunged_elsewhere("s251-reindex-erasure", SOURCE_S, T_EXPUNGE));

    let reindexed = b.corpus.reindex(T_LATER);
    assert!(reindexed.is_ok(), "reindex after the erasure completes: {reindexed:?}");
    let after = b.corpus.float_nearest_per_signal(WORD, 10);
    assert!(
        !float_sources(&after).contains(&SOURCE_S.to_string()),
        "a reindex never reintroduces a covered source (S-251 item 4)"
    );
}

/// S-251 cleanup rule: the covered hits stay out after a reopen. The cleanup runs again at open
/// for covered chunks that still hold derived state.
#[test]
fn s251_covered_chunks_stay_dropped_after_reopen() {
    let _guard = shared_lock();
    let b = Device::open("s251-reopen");
    b.corpus.ingest(TEXT_S_DENSE, SOURCE_S, T_INGEST).expect("B ingests S");
    b.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("B ingests T");
    b.deliver_erasures(expunged_elsewhere("s251-reopen-erasure", SOURCE_S, T_EXPUNGE));
    let b = b.reopen();

    let after = b.corpus.bm25_top_k_by_source(WORD, 10).expect("keyword recall");
    assert_eq!(sources(&after), vec![SOURCE_T.to_string()], "the covered source stays out after reopen (S-251)");
}

/// guard_: S-251 never marks a whole source removed on receive, so a later re-add with new text
/// stays visible.
/// No Swift twin by name: covered by `s251LaterReAddAndUnaffectedSourceStayRetrievable`.
#[test]
fn guard_a_later_readd_stays_visible_after_the_erasure() {
    let _guard = shared_lock();
    let b = Device::open("s251-guard-readd");
    b.corpus.ingest(TEXT_S_DENSE, SOURCE_S, T_INGEST).expect("B ingests S");
    b.deliver_erasures(expunged_elsewhere("s251-guard-readd-erasure", SOURCE_S, T_EXPUNGE));
    b.corpus.ingest(TEXT_Y, SOURCE_S, T_REINGEST).expect("B re-ingests S with new text");

    let hits = b.corpus.recall("revised archive", 10, T_REINGEST).expect("recall");
    assert!(
        hits.iter().any(|hit| hit.chunk.source_id == SOURCE_S && hit.chunk.text == TEXT_Y),
        "the re-added text is recalled"
    );
}
