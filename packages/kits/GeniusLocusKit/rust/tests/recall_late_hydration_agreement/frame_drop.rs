// codechi:test rit
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use locus_kit::drawer_id_mint::set_sequential_drawer_ids;
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};

use crate::attached_corpus::{attached_corpus, register_attached};

use super::support::{frame, labels, open, NOW};

#[test]
fn h_hybrid_fuses_before_the_frame_drop_corpus_only_filters_first() {
    set_sequential_drawer_ids(true);
    let (mut coord, h) = open();
    let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
    let mut ids = Vec::new();
    for (i, content) in ["needle needle needle", "needle good", "needle good thing"].iter().enumerate() {
        let drawer = coord.capture(&h, frame(content, "filter-room"), NOW + i as i64).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        ids.push(drawer.id);
    }
    set_sequential_drawer_ids(false);
    register_attached(&mut coord, &h, corpus);
    let mut now = NOW + 1000;
    let mut run = |mode: GLKRecallMode| {
        let mut f = RecallFrame::new(vec![Filter::Unconfirmed, Filter::ContentMatches("good".into())]);
        f.hydration_level = HydrationLevel::Full;
        let req = GLKRecallRequest::new(f, mode, GLKRecallScoring::Raw, 2, RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal)
            .with_query_text("needle");
        now += 100_000;
        labels(&coord.recall_scored(&h, req, now).expect("recall"), &ids)
    };
    // Hybrid takes the top two of the fused lists, then drops the row the
    // frame excludes (d0, the BM25 leader); CorpusOnly removes it first.
    assert_eq!(run(GLKRecallMode::Hybrid), ["d1"]);
    assert_eq!(run(GLKRecallMode::CorpusOnly), ["d1", "d2"]);
}
