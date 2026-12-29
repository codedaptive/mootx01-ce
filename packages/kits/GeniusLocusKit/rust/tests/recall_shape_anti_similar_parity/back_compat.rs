// codechi:test rit
// (d) back-compat: nil shape and empty anti_similar_lanes fuse byte-identically.

use std::collections::{HashMap, HashSet};

use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallShape,
    RecallFallbackPolicy,
    RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use crate::attached_corpus::{attached_corpus, register_attached};

use super::support::{cap_frame, make_vector_store, minilm_monotonic_config, open_one, DRAWER_COUNT, NOW};

// (d) back-compat — nil shape and empty anti_similar_lanes are byte-identical.
#[test]
fn empty_anti_similar_equals_nil() {
    // No frontier cut is asserted here: three distinct directions exercise
    // nil/empty equality over every returned hit without the 80-row tail.
    let (mut coord, h) = open_one();
    let corpus = attached_corpus(&coord, &h, vec![minilm_monotonic_config()]);
    let vector_store = make_vector_store();
    for i in 0..3 {
        let content = format!("doc{i} {}", vec!["word"; i + 1].join(" "));
        let drawer = coord.capture(&h, cap_frame(&content), NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        vector_store.add_vector(&drawer.id, &corpus.embed(&content).expect("embed"), &corpus.model_id(), "1", NOW)
            .expect("add_vector");
    }
    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);
    let query = "queryword";

    // Both use the engine default frontier_k (no override) → whole corpus in the
    // dense pool → pure back-compat comparison, no truncation.
    let nil_req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        DRAWER_COUNT,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text(query);
    let empty_req = nil_req
        .clone()
        .with_recall_shape(RecallShape::new(HashMap::new(), None).with_anti_similar_lanes(HashSet::new()));

    let nil_result = coord.recall_scored(&h, nil_req, NOW + 1000).expect("recall nil");
    let empty_result = coord.recall_scored(&h, empty_req, NOW + 1001).expect("recall empty");

    let nil_ids: Vec<&String> = nil_result.hits.iter().map(|hh| &hh.id).collect();
    let empty_ids: Vec<&String> = empty_result.hits.iter().map(|hh| &hh.id).collect();
    assert_eq!(
        nil_ids, empty_ids,
        "empty anti_similar_lanes must produce the same unionBest id order as nil shape"
    );
    for (a, b) in nil_result.hits.iter().zip(empty_result.hits.iter()) {
        assert_eq!(a.id, b.id);
        assert_eq!(
            a.score.final_score, b.score.final_score,
            "unionBest fused final must be byte-identical for {}",
            a.id
        );
        assert_eq!(
            a.score.dense, b.score.dense,
            "unionBest dense column must be byte-identical for {}",
            a.id
        );
    }
}
