use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use intellectus_lib::{Intellectus, NoOpSink, StatsSink};

use super::support::{global_lock, locus_only_params, make_stores, test_owner, CapturingSink};

// MARK: - §D6-counters: storeError dark counters (gate-2 chain sentence)

/// The dense-lane storeError chain COUNTER half (status + COUNTER + no fake
/// evidence). Lives in THIS binary — not recall_scored_parity — because the
/// global Intellectus enable would crosstalk with that binary's parallel
/// tests and weaken the force-proof; here the global_lock serializes and the
/// sink captures only this test's emissions.
#[test]
fn dense_store_error_emits_dark_and_store_error_counters() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(Arc::clone(&sink) as Arc<dyn StatsSink>);
    Intellectus::set_enabled(true);

    use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
    use locus_kit::filter::{Filter, RecallFrame};
    use locus_kit::frames::CaptureFrame;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;


    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let h = coord.provision(
        new_database, store, storage, None,
        test_owner(),
        locus_only_params("d6-counters"),
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();

    let drawer = coord.capture(
        &h,
        CaptureFrame::new(
            "store error counter chain photosynthesis",
            CaptureChannel::Typed,
            "d6-counter-room",
            LatticeAnchor::udc("0"),
            "test-agent",
            "test-embed-v1",
        ),
        1_700_000_000,
    ).expect("capture");

    let corpus = crate::attached_corpus::attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    assert!(corpus.index_content(&drawer.id, 1_700_000_000).expect("index"), "captured drawer must index");
    crate::attached_corpus::register_attached(&mut coord, &h, Arc::clone(&corpus));

    // Force storeError on the next float_nearest (single-use test seam).
    corpus.test_force_float_store_error("forced-d6-counter");

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("photosynthesis store error counter chain");
    let result = coord.recall_scored(&h, req, 1_700_000_001).expect("recall survives");

    assert_eq!(result.dense_lane_status.as_deref(), Some("dark:storeError"));
    assert!(sink.count_named("glk.recall.dense_lane_dark") >= 1,
        "glk.recall.dense_lane_dark must emit on storeError");
    assert!(sink.count_named("corpus.float_lane.store_error") >= 1,
        "corpus.float_lane.store_error must emit on forced store error");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
