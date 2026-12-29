// codechi:test zit
use super::*;

#[test]
fn named_minilm_float_lane_is_available() {
    let _guard = shared_lock();
    let corpus = make_corpus_host_provider();
    corpus
        .ingest("dense semantic lane content for the float path", "doc-float", NOW_MILLIS)
        .expect("ingest must succeed");
    // Unlike Deterministic (which opts out of the float lane), a named
    // provider supplies embed_float, so the dense lane returns Hits or
    // (if no rows matched) a non-opt-out outcome — never
    // UnavailableProviderOptOut.
    let outcome = corpus.float_nearest("dense semantic lane", 5);
    assert!(
        !matches!(outcome, FloatLaneOutcome::UnavailableProviderOptOut),
        "named provider must expose the float lane; got {:?}",
        outcome
    );
}

#[test]
fn float_farthest_per_signal_ranks_dissimilar_first() {
    let _guard = shared_lock();
    let corpus = make_directional_corpus();
    corpus.ingest("alpha alpha alpha", "src-alpha", NOW_MILLIS).expect("ingest");
    corpus
        .ingest("omega omega omega different words", "src-omega", NOW_MILLIS)
        .expect("ingest");

    let nearest = corpus.float_nearest_per_signal("alpha alpha alpha", 5);
    let farthest = corpus.float_farthest_per_signal("alpha alpha alpha", 5);

    let near_ids = ids_of(&nearest[0].1);
    let far_ids = ids_of(&farthest[0].1);
    assert_eq!(near_ids.len(), 2, "nearest must surface both sources");
    assert_eq!(far_ids.len(), 2, "farthest must surface both sources");
    // The query direction matches src-alpha → nearest first; farthest must
    // place src-alpha LAST and the dissimilar src-omega FIRST.
    assert_eq!(near_ids.first().map(|s| s.as_str()), Some("src-alpha"));
    assert_eq!(far_ids.first().map(|s| s.as_str()), Some("src-omega"));
    assert_eq!(far_ids.last().map(|s| s.as_str()), Some("src-alpha"));
}

#[test]
fn float_farthest_per_signal_empty_query_yields_empty_per_signal() {
    let _guard = shared_lock();
    let corpus = make_directional_corpus();
    let zero = corpus.float_farthest_per_signal("x", 0);
    let empty = corpus.float_farthest_per_signal("", 5);
    assert!(zero.iter().all(|(_, o)| matches!(o, FloatLaneOutcome::EmptyQuery)));
    assert!(empty.iter().all(|(_, o)| matches!(o, FloatLaneOutcome::EmptyQuery)));
}

#[test]
fn float_nearest_per_signal_unchanged_by_interleaved_farthest() {
    let _guard = shared_lock();
    let corpus = make_directional_corpus();
    corpus.ingest("alpha alpha alpha", "src-alpha", NOW_MILLIS).expect("ingest");
    corpus
        .ingest("omega omega omega different", "src-omega", NOW_MILLIS)
        .expect("ingest");

    let near1 = corpus.float_nearest_per_signal("alpha alpha alpha", 5);
    let _ = corpus.float_farthest_per_signal("alpha alpha alpha", 5);
    let near2 = corpus.float_nearest_per_signal("alpha alpha alpha", 5);
    assert_eq!(ids_of(&near1[0].1), ids_of(&near2[0].1));
}
