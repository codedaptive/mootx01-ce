// codechi:test rit
use super::*;

/// S-251 item 2, keyword read fault: the spy is `WriteLog`'s read arm on the `iix_termfreqs`
/// queries. The keyword index loads on its first query and is cached only after a successful load,
/// and ingest does not query the keyword table, so the arm lands on the first load. The fault must
/// fire (asserted first), and the reader must return a structured error, not an empty ranking.
/// No Swift twin: the Swift keyword read-fault test exercises direct hybrid recall instead.
#[test]
fn s251_bm25_keyword_read_fault_is_a_structured_error() {
    let _guard = shared_lock();
    let estate = Estate::open("s251-keyword-fault");
    let log = Arc::new(WriteLog::default());
    let storage = faulting(&estate.storage, &log);
    let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("open corpus");
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).expect("ingest S");

    log.arm_reads("iix_termfreqs");
    let result = corpus.bm25_top_k_by_source(QUERY, 10);
    log.disarm_reads();
    assert!(log.read_faults() >= 1, "the injected fault fired on the first keyword load");
    assert!(result.is_err(), "a keyword-table read fault is a structured error, not an empty ranking: {result:?}");
}

/// S-251 item 2, keyword read fault through the direct public hybrid recall: the same first-load arm,
/// with the handles opened before the arm. The fault must fire, and the recall must return a
/// structured error, not a vector-only result.
#[test]
fn s251_direct_hybrid_keyword_read_fault_is_an_error() {
    let _guard = shared_lock();
    let estate = Estate::open("s251-direct-fault");
    let log = Arc::new(WriteLog::default());
    let storage = faulting(&estate.storage, &log);
    let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("open corpus");
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).expect("ingest S");
    let handles = direct_handles(&storage, &corpus);

    log.arm_reads("iix_termfreqs");
    let outcome = direct_recall_with(&corpus, &handles, 1);
    log.disarm_reads();
    assert!(log.read_faults() >= 1, "the injected fault fired on the first keyword load of the recall");
    assert!(outcome.is_err(), "a keyword-table read fault is a structured error, not a vector-only result: {outcome:?}");
}
