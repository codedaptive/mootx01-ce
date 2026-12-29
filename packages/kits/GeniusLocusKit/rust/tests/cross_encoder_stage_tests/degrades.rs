// codechi:test rit
// Degrades: each refusal carries its reason and the incoming order, and the
// strict lane refuses ineligible content before the classifier.

use corpus_kit::encoder::RerankDirective;
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::cross_encoder_stage::{reason, CrossEncoderStatus, DEGRADED_STAGE};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use crate::attached_corpus::{attached_corpus, register_attached};

use super::open_estate;
use super::support::{empty_estate, ids, pool_page, request, FakePairScorer, NOW, QUERY};

#[test]
// slow: all four refusal paths preserve incoming order on the 200-row cross_encoder_stage/ledger fixture in tests/golden/recall_outputs.json.
fn degrades_carry_their_reason_and_the_incoming_order() {
    let (mut coord, h) = open_estate();
    let plain = coord.recall_scored(&h, request(20, Some(QUERY), None, None), NOW + 1000).unwrap();
    let wide = pool_page(&coord, &h);
    let pool_head: Vec<String> = wide.hits.iter().take(20).map(|h| h.id.clone()).collect();

    let unknown = coord
        .recall_scored(
            &h,
            request(20, Some(QUERY), None, Some({ let mut directive = RerankDirective::apply(None); directive.profile_id = "nope-v9".into(); directive })),
            NOW + 1000,
        )
        .unwrap();
    assert_eq!(ids(&unknown), ids(&plain));
    let r = unknown.cross_encoder.as_ref().unwrap();
    assert_eq!(r.status, CrossEncoderStatus::Degraded);
    assert_eq!(r.reason.as_deref(), Some(reason::PROFILE_UNKNOWN));
    assert!(unknown.degraded_stages.iter().any(|s| s == DEGRADED_STAGE));

    let no_model = coord
        .recall_scored(&h, request(20, Some(QUERY), None, Some(RerankDirective::apply(None))), NOW + 1000)
        .unwrap();
    assert_eq!(ids(&no_model), pool_head);
    let r = no_model.cross_encoder.as_ref().unwrap();
    assert_eq!(r.status, CrossEncoderStatus::Degraded);
    // Without the feature the stage reports `capability_off`; with it, the
    // first rerank checks the model, finds no directory (no resolver is
    // configured in this test) and the lane is off with `model_unavailable`.
    #[cfg(feature = "cross-encoder")]
    assert_eq!(r.reason.as_deref(), Some(reason::MODEL_UNAVAILABLE));
    #[cfg(not(feature = "cross-encoder"))]
    assert_eq!(r.reason.as_deref(), Some(reason::CAPABILITY_OFF));
    assert!(!coord.is_pair_scorer_registered(&h));

    let no_query = coord
        .recall_scored(&h, request(20, None, None, Some(RerankDirective::apply(None))), NOW + 1000)
        .unwrap();
    let r = no_query.cross_encoder.as_ref().unwrap();
    assert_eq!(r.status, CrossEncoderStatus::Degraded);
    assert_eq!(r.reason.as_deref(), Some(reason::NO_QUERY_TEXT));

    let (scorer, _) = FakePairScorer::new("none", true);
    coord.register_pair_scorer(&h, scorer);
    let failed = coord
        .recall_scored(&h, request(20, Some(QUERY), None, Some(RerankDirective::apply(None))), NOW + 1000)
        .unwrap();
    assert_eq!(ids(&failed), pool_head);
    let r = failed.cross_encoder.as_ref().unwrap();
    assert_eq!(r.status, CrossEncoderStatus::Degraded);
    assert_eq!(r.reason.as_deref(), Some(reason::SCORER_FAILED));
    assert!(failed.degraded_stages.iter().any(|s| s == DEGRADED_STAGE));
}

#[test]
fn strict_rerank_refuses_ineligible_content_before_the_classifier() {
    let (mut coord, h) = empty_estate();
    // A real lexical prose hit exercises transcript rejection, not an empty fetch.
    // The unrelated row keeps the query terms discriminative for BM25.
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    for content in ["ledger note reconciled by clerk", "orchard apples planting"] {
        let drawer = coord.estate_for(&h).unwrap().capture(CaptureFrame::new(
            content, CaptureChannel::Typed, "cross-stage-tests",
            LatticeAnchor::udc("0"), "test-agent", "test-embed-v1",
        ), NOW).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer {} must index", drawer.id);
    }
    register_attached(&mut coord, &h, corpus);
    let plain = coord.recall_scored(&h, request(20, Some(QUERY), None, None), NOW + 1000).unwrap();
    assert!(!plain.hits.is_empty(), "strict rejection must start from a nonempty prose pool");
    let (scorer, calls) = FakePairScorer::new("none", false);
    coord.register_pair_scorer(&h, scorer);
    let result = coord
        .recall_scored(&h, request(20, Some(QUERY), None, Some(RerankDirective::strict_transcript(None))), NOW + 1000)
        .unwrap();
    let report = result.cross_encoder.as_ref().expect("report");
    assert!(result.hits.is_empty());
    assert_eq!(report.status, CrossEncoderStatus::Degraded);
    assert_eq!(report.reason.as_deref(), Some(reason::STRICT_TRANSCRIPT_INELIGIBLE));
    assert!(calls.lock().unwrap().is_empty());
}
