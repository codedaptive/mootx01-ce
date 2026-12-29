// codechi:test rit
use genius_locus_kit::cross_encoder_stage::CrossEncoderStatus;
use super::support::{ordinary_rerank, request, seed, NOW};

#[cfg(all(feature = "test-seams", feature = "cross-encoder"))]
use std::sync::Arc;
#[cfg(all(feature = "test-seams", feature = "cross-encoder"))]
use super::support::{seed_with_scorer, Scorer};
#[cfg(all(feature = "test-seams", feature = "cross-encoder"))]
use crate::fixed_directory_resolver::FixedDirectoryResolver;

#[test]
fn independent_candidates_and_provider_exclusion() {
    let seed = seed(true);
    let f = &seed.fixture;
    #[cfg(feature = "test-seams")]
    seed.corpus.test_reset_bm25_query_invocation_count();
    let lexical = seed.corpus.bm25_top_k_by_source(&f.query, 1).expect("bm25 read");
    assert_eq!(lexical.first().map(|x| &x.0), seed.ids.get(&f.expected.lexical_first));
    assert!(!lexical.iter().any(|x| Some(&x.0) == seed.ids.get(&f.expected.outside_lexical_head)));
    #[cfg(feature = "test-seams")]
    {
        assert_eq!(seed.corpus.test_bm25_query_invocation_count(), 1,
            "the lexical positive control must reach the BM25 invocation counter");
        seed.corpus.test_reset_bm25_query_invocation_count();
        assert_eq!(seed.corpus.test_bm25_query_invocation_count(), 0);
    }
    seed.calls.reset();
    let result = seed.coord.query_signal(&seed.handle, request(&seed), NOW + 1).unwrap();
    #[cfg(feature = "test-seams")]
    assert_eq!(seed.corpus.test_bm25_query_invocation_count(), 0,
        "selected RI must bypass BM25 execution, not only discard lexical hits");
    assert_eq!(result.result_kind, "sources");
    assert_eq!(result.items.first().map(|x| &x.id), seed.ids.get(&f.expected.dense_first));
    assert_eq!(result.items.first().map(|x| &x.content), f.sources.iter().find(|x| x.key == f.expected.dense_first).map(|x| &x.text));
    assert_eq!(result.read_receipt.availability, "available");
    assert_eq!(result.read_receipt.candidate_origin, f.expected.candidate_origin);
    assert_eq!(result.read_receipt.resolved_model_id.as_deref(), Some(f.model.as_str()));
    assert_eq!(result.read_receipt.representation.as_deref(), Some(f.expected.representation.as_str()));
    assert_eq!(result.read_receipt.fallback, f.expected.fallback);
    assert_eq!(seed.calls.count(&format!("{}.float", f.model)), f.expected.selected_float_calls);
    for key in [format!("{}.binary", f.model), format!("{}.float", f.excluded_model),
        format!("{}.binary", f.excluded_model), "graph".into(), "arctic".into(), "span-rows".into(), "minilm-score".into()] {
        assert_eq!(seed.calls.count(&key), f.expected.excluded_provider_calls, "excluded stage {key} ran");
    }
    let control = seed.coord.recall_scored(&seed.handle, ordinary_rerank(&seed), NOW + 1).unwrap();
    assert_eq!(control.cross_encoder.unwrap().status, CrossEncoderStatus::Applied);
    assert!(seed.calls.count("minilm-score") > 0, "registered scorer spy must be reachable by the positive control");
    #[cfg(feature = "test-seams")]
    assert!(seed.corpus.test_bm25_query_invocation_count() > 0,
        "the same warmed index remains observable through ordinary recall");
}

#[cfg(all(feature = "test-seams", feature = "cross-encoder"))]
#[test]
fn selected_signal_never_cold_loads_pair_scorer() {
    let mut seed = seed_with_scorer(true, false);
    seed.coord.set_model_directory_resolver(Box::new(FixedDirectoryResolver(std::env::temp_dir())));
    let calls = seed.calls.clone();
    seed.coord.install_pair_scorer_maker(Some(Box::new(move |_, _, _| {
        calls.record("minilm-factory");
        Ok(Arc::new(Scorer::new(calls.clone())))
    })));
    let result = seed.coord.query_signal(&seed.handle, request(&seed), NOW + 1).unwrap();
    assert!(!result.items.is_empty());
    assert_eq!(seed.calls.count("minilm-factory"), 0);
    assert_eq!(seed.calls.count("minilm-score"), 0);
    assert!(!seed.coord.is_pair_scorer_registered(&seed.handle));
    let control = seed.coord.recall_scored(&seed.handle, ordinary_rerank(&seed), NOW + 1).unwrap();
    assert_eq!(control.cross_encoder.unwrap().status, CrossEncoderStatus::Applied);
    assert_eq!(seed.calls.count("minilm-factory"), 1);
    assert!(seed.calls.count("minilm-score") > 0);
}
