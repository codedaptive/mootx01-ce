// codechi:test rit
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, PairScorer, RerankDirective};
use genius_locus_kit::cross_encoder_stage::CrossEncoderStatus;
use genius_locus_kit::recall_settings::{CandidatePick, RecallSettings};

use super::support::{open_estate, request, NOW};

// ── the pool through the shipping path ────────────────────────────────────────

/// Records the drawer tag of every candidate it scores.
struct TagScorer {
    profile: CrossEncoderProfile,
    tags: Arc<Mutex<Vec<String>>>,
}

impl PairScorer for TagScorer {
    fn profile(&self) -> &CrossEncoderProfile { &self.profile }
    fn backend(&self) -> &str { "tags" }
    fn score(&self, _query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        let tag = spans.iter().flat_map(|s| s.split(' ')).find(|w| w.starts_with("tag") && w.ends_with("zz"))
            .unwrap_or("untagged").to_string();
        self.tags.lock().unwrap().push(tag);
        Ok(spans.iter().map(|_| 0.0).collect())
    }
}

struct QueryAxis;
impl genius_locus_kit::span_rerank::SpanRerankEncoding for QueryAxis {
    fn model_id(&self) -> &str { "pool-pick-span" }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, genius_locus_kit::span_rerank::SpanRerankError> {
        Ok(vec![1.0, 0.0, 0.0, 0.0])
    }
}

/// One stored span row, on the query's axis, for `target` alone.
struct OneSpan { target: String }
impl genius_locus_kit::span_rerank::SpanVectorReading for OneSpan {
    fn span_vectors(&self, ids: &[String], _model: &str)
        -> Result<HashMap<String, Vec<genius_locus_kit::span_rerank::SpanRerankVector>>, genius_locus_kit::span_rerank::SpanRerankError> {
        Ok(ids.iter().filter(|id| **id == self.target).map(|id| (id.clone(), vec![genius_locus_kit::span_rerank::SpanRerankVector {
            index: 0, int8: vec![127, 0, 0, 0], scale: 1.0 / 127.0, start_word: 0, end_word: 3,
            content_version: String::new(),
        }])).collect())
    }
}

/// The legacy pool reads the span lane in the shipping path: a row the BM25
/// and dense lanes both rank below 3 but whose span cosine is the best is in a
/// pool of 3 (rank 1 of every lane). The pick before the parity fix read five
/// lanes without span and would leave it out.
#[test]
fn the_legacy_pool_reads_the_span_lane_through_the_shipping_path() {
    // Three rows per query term leave candidates past lexical rank ten while
    // keeping the tested three-row pool independent of any rank-1 id tie.
    let (mut coord, h) = open_estate(12);
    let (_, f) = coord.plan_and_fetch_union_best(&h, &request(None), NOW + 1000).unwrap();
    let dense_rank: HashMap<&String, usize> = f.dense_list.iter().enumerate().map(|(i, (id, _))| (id, i + 1)).collect();
    let target = f.bm25_list.iter().skip(10).map(|(id, _)| id)
        .find(|id| dense_rank.get(id).map_or(true, |r| *r > 3)).expect("a row deep in both lanes").clone();
    assert!(f.lexical_rank_by_id[&target] > 10);
    // The setup the gate depends on: no supply lane ranks the target in its
    // first three (so the five-lane pick before the parity fix leaves it out
    // of a pool of 3), and at most three rows rank first in any lane (so the
    // pool of 3 is every lane's rank 1 with no tie broken by a random id).
    let position = |list: &[(String, f32)]| list.iter().position(|(id, _)| *id == target).map(|i| i + 1);
    assert!(position(&f.vector_list).map_or(true, |r| r > 3));
    assert!(position(&f.locus_list).map_or(true, |r| r > 3));
    assert!(f.graph_score_map.get(&target).map_or(true, |(r, _)| *r + 1 > 3));
    let mut firsts: std::collections::HashSet<String> = [f.bm25_list.first(), f.dense_list.first(), f.vector_list.first(), f.locus_list.first()]
        .into_iter().flatten().map(|(id, _)| id.clone()).collect();
    firsts.extend(f.graph_score_map.iter().filter(|(_, (r, _))| *r == 0).map(|(id, _)| id.clone()));
    firsts.insert(target.clone());
    assert!(firsts.len() <= 3, "rank-1 rows {firsts:?}");
    // The pool load reads no bodies (GENIUSLOCUSKIT_SPEC § Plan, fetch), so the
    // target's tag comes from its stored row.
    let body = coord.estate_for(&h).unwrap().get_drawers(&[target.as_str()]).unwrap()
        .into_iter().next().expect("the target's row").content;
    let tag = body.split(' ').find(|w| w.starts_with("tag")).unwrap().to_string();
    coord.register_span_rerank(&h, Arc::new(QueryAxis), Arc::new(OneSpan { target: target.clone() }), 30);
    let tags = Arc::new(Mutex::new(Vec::new()));
    coord.register_pair_scorer(&h, Arc::new(TagScorer { profile: CrossEncoderProfile::minilm_l6(), tags: Arc::clone(&tags) }));
    coord.provision_cross_encoder_limits(&h, 3, 3, 3).unwrap();
    coord.set_recall_settings(RecallSettings { effort: None, candidate_pick: Some(CandidatePick::Legacy) });
    let result = coord.recall_scored(&h, request(Some(RerankDirective::apply(Some("pool")))), NOW + 1000).unwrap();
    assert_eq!(result.cross_encoder.as_ref().map(|r| r.status), Some(CrossEncoderStatus::Applied));
    let scored = tags.lock().unwrap().clone();
    assert_eq!(scored.len(), 3);
    assert!(scored.contains(&tag), "the span lane's rank-1 row {tag} must be pooled; scored {scored:?}");
}
