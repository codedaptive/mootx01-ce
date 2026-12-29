//! Gate for the scope-first lexical read under an identity scope
//! (GENIUSLOCUSKIT_SPEC 4.20.0, lane 2; LOCUSKIT_SPEC B-11b).
//!
//! One drawer that matches the query weakly; `STRONG_ROWS` drawers that match
//! it strongly, with the lexical depth set to `STRONG_ROWS`. Unscoped, the
//! lexical top-`STRONG_ROWS` holds only the strong rows, so the weak row ranks
//! one past the depth and is cut. Scoped
//! to the weak drawer's id, the lane must rank that row and return it, and a
//! scope naming strong rows returns only those. A depth change is not served
//! from the fetch cache: its key carries the lexical depth. Twin of Swift
//! `IdScopedLexicalLaneTests`.

use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

use crate::flat_provider::FlatProvider;

const NOW: i64 = 1_700_000_000;

/// The strong rows and the lexical depth. Equal, so the unscoped top-10 holds
/// only strong rows and the weak row ranks 11th of 11; at least 3, for the
/// three-row scope below.
const STRONG_ROWS: usize = 10;

fn frame(content: &str) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "id-scoped-lexical-tests",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-embed-v1",
    );
    f.wing = Some("one".to_string());
    f
}

fn request(query: &str, ids: Option<Vec<String>>) -> GLKRecallRequest {
    let mut chain = vec![Filter::Unconfirmed];
    if let Some(ids) = ids {
        chain.push(Filter::IdIn(ids));
    }
    GLKRecallRequest::new(
        RecallFrame::new(chain),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
    .with_query_text(query)
}

#[test]
// `STRONG_ROWS` stronger matches fill the lexical top-`STRONG_ROWS` cut and push the wanted row past it.
fn id_scope_ranks_the_scoped_drawer_past_the_estate_wide_cut() {
    let mut coord = EstateCoordinator::new();
    coord.set_lexical_depth_for_tests(STRONG_ROWS);
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    let corpus = crate::attached_corpus::attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(FlatProvider) }]);

    // One batch files the weak drawer then the strong ones, and one structural batch indexes
    // them all: every drawer's lexical row is written, with no per-drawer basis settle.
    let frames = std::iter::once(frame("plans quiet garden bench morning tea cousin letter"))
        .chain((0..STRONG_ROWS).map(|_| frame("plans travel plans travel")))
        .collect();
    let mut strong = coord.capture_batch(&h, frames, NOW).expect("capture batch");
    let weak = strong.remove(0);
    let ids: Vec<String> = std::iter::once(&weak).chain(&strong).map(|d| d.id.clone()).collect();
    assert_eq!(corpus.index_content_structural_batch(&ids, NOW).expect("index batch"), STRONG_ROWS + 1,
        "every captured drawer must index");
    crate::attached_corpus::register_attached(&mut coord, &h, corpus);

    let query = "plans travel";
    let unscoped = coord.recall_scored(&h, request(query, None), NOW + 5_000).expect("recall");
    assert!(
        !unscoped.hits.iter().any(|hit| hit.id == weak.id),
        "unscoped recall is not expected to surface the weak drawer",
    );
    // The same recall is served from the fetch cache (no lexical read); at depth 11 (the
    // depth plus one) its key differs, so the lane is read again; the depth is then restored.
    coord.recall_scored(&h, request(query, None), NOW + 5_000).expect("recall");
    let warm = coord.last_recall_read_counts(&h).expect("counts");
    assert_eq!(warm.lexical_reads, 0, "the same recall at the same depth is served from the fetch cache (got {warm:?})");
    coord.set_lexical_depth_for_tests(STRONG_ROWS + 1);
    coord.recall_scored(&h, request(query, None), NOW + 5_000).expect("recall");
    let deeper = coord.last_recall_read_counts(&h).expect("counts");
    assert_eq!(deeper.lexical_reads, 1, "a recall at another lexical depth reads the lane again (got {deeper:?})");
    coord.set_lexical_depth_for_tests(STRONG_ROWS);

    // The lexical read itself takes the lowered depth: 11 rows match, 10 are read.
    let (_, fetched) = coord
        .plan_and_fetch_union_best(&h, &request(query, None), NOW + 5_000)
        .expect("fetch");
    assert_eq!(fetched.lexical_rank_by_id.len(), STRONG_ROWS, "the lexical read stops at the depth");
    let scoped = coord
        .recall_scored(&h, request(query, Some(vec![weak.id.clone()])), NOW + 5_000)
        .expect("recall");
    assert_eq!(scoped.hits.len(), 1, "the scope holds exactly one drawer");
    assert_eq!(scoped.hits[0].id, weak.id, "the scoped drawer must be found under its id scope");
    let three: Vec<String> = strong.iter().take(3).map(|d| d.id.clone()).collect();
    let scoped_strong = coord
        .recall_scored(&h, request(query, Some(three.clone())), NOW + 5_000)
        .expect("recall");
    let mut got: Vec<String> = scoped_strong.hits.iter().map(|hit| hit.id.clone()).collect();
    got.sort();
    let mut want = three.clone();
    want.sort();
    assert_eq!(got, want, "only the scoped strong rows return");
    assert!(!scoped_strong.hits.iter().any(|hit| hit.id == weak.id));
}
