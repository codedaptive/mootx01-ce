//! Gate for the scope-first lexical read (GENIUSLOCUSKIT_SPEC 4.17.0, lane 2).
//!
//! One drawer in wing `alpha` that matches the query weakly; `BETA_ROWS`
//! drawers in wing `beta` that match it strongly, with the lexical depth set to
//! `BETA_ROWS`. Unscoped, the lexical top-`BETA_ROWS` holds only `beta` rows, so
//! `alpha`'s row ranks one past the depth and is cut. Scoped to `alpha`, the
//! lane must rank `alpha`'s own row and return it. A depth change is not served
//! from the fetch cache: its key carries the lexical depth. Twin of Swift
//! `WingScopedLexicalLaneTests`.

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

/// The `beta` rows and the lexical depth. Equal, so the unscoped cut holds only
/// `beta` rows (`alpha` ranks 51st of 51) and the scoped `beta` read takes every
/// `beta` row. 50 > 4 × 10 (the request's limit): the tie at the cut runs past
/// the 4N window of 40 with rows left over, so the reply is the empty
/// determinate prefix marked `tie.nonDeterminate`.
const BETA_ROWS: usize = 50;

fn frame(content: &str, wing: &str) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "wing-scoped-lexical-tests",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-embed-v1",
    );
    f.wing = Some(wing.to_string());
    f
}

fn request(query: &str, wing: Option<&str>) -> GLKRecallRequest {
    let mut chain = vec![Filter::Unconfirmed];
    if let Some(w) = wing {
        chain.push(Filter::InWing(w.to_string()));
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
// `BETA_ROWS` stronger matches fill the lexical top-`BETA_ROWS` cut, and their tie exceeds the 4N window.
fn wing_scope_ranks_the_wings_own_drawer_past_the_estate_wide_cut() {
    let mut coord = EstateCoordinator::new();
    coord.set_lexical_depth_for_tests(BETA_ROWS);
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    let corpus = crate::attached_corpus::attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(FlatProvider) }]);

    // The wanted drawer: one query term, many other words (weak BM25). Then `BETA_ROWS` stronger
    // matches in another wing: both query terms, nothing else. One batch files them all, and
    // one structural batch indexes them: every drawer's lexical row is written, with no
    // per-drawer basis settle.
    let frames = std::iter::once(frame("plans quiet garden bench morning tea cousin letter", "alpha"))
        .chain((0..BETA_ROWS).map(|_| frame("plans travel plans travel", "beta")))
        .collect();
    let drawers = coord.capture_batch(&h, frames, NOW).expect("capture batch");
    let alpha = drawers[0].clone();
    let ids: Vec<String> = drawers.iter().map(|d| d.id.clone()).collect();
    assert_eq!(corpus.index_content_structural_batch(&ids, NOW).expect("index batch"), BETA_ROWS + 1,
        "every captured drawer must index");
    crate::attached_corpus::register_attached(&mut coord, &h, corpus);

    let query = "plans travel";
    // Unscoped: the estate-wide lexical top-`BETA_ROWS` is beta rows only.
    let unscoped = coord.recall_scored(&h, request(query, None), NOW + 5_000).expect("recall");
    assert!(
        !unscoped.hits.iter().any(|hit| hit.id == alpha.id),
        "unscoped recall is not expected to surface the weak alpha drawer",
    );
    // The same recall is served from the fetch cache (no lexical read); at depth 51 (the
    // depth plus one) its key differs, so the lane is read again; the depth is then restored.
    coord.recall_scored(&h, request(query, None), NOW + 5_000).expect("recall");
    let warm = coord.last_recall_read_counts(&h).expect("counts");
    assert_eq!(warm.lexical_reads, 0, "the same recall at the same depth is served from the fetch cache (got {warm:?})");
    coord.set_lexical_depth_for_tests(BETA_ROWS + 1);
    coord.recall_scored(&h, request(query, None), NOW + 5_000).expect("recall");
    let deeper = coord.last_recall_read_counts(&h).expect("counts");
    assert_eq!(deeper.lexical_reads, 1, "a recall at another lexical depth reads the lane again (got {deeper:?})");
    coord.set_lexical_depth_for_tests(BETA_ROWS);

    // The lexical read itself takes the lowered depth: 51 rows match, 50 are read.
    let (_, fetched) = coord
        .plan_and_fetch_union_best(&h, &request(query, None), NOW + 5_000)
        .expect("fetch");
    assert_eq!(fetched.lexical_rank_by_id.len(), BETA_ROWS, "the lexical read stops at the depth");
    // Scoped to alpha: the scope's own drawer is ranked and returned.
    let scoped = coord.recall_scored(&h, request(query, Some("alpha")), NOW + 5_000).expect("recall");
    assert_eq!(scoped.hits.len(), 1, "the alpha wing holds exactly one drawer");
    assert_eq!(scoped.hits[0].id, alpha.id, "the wing's own drawer must be found under scope");
    // Scoped to beta: `BETA_ROWS` identical rows tie on every lane, and time is
    // never a tie-break (ruling 2026-09-28), so the tie group exceeds the
    // 4N window and the reply is the empty determinate prefix, marked
    // tie.nonDeterminate: no arbitrary member of an unresolved tie is
    // returned, and nothing from alpha leaks in.
    let beta = coord.recall_scored(&h, request(query, Some("beta")), NOW + 5_000).expect("recall");
    assert!(beta.hits.is_empty(), "{:?}", beta.hits.iter().map(|h| &h.id).collect::<Vec<_>>());
    assert!(beta.degraded_stages.iter().any(|s| s == "tie.nonDeterminate"), "{:?}", beta.degraded_stages);
    assert!(!beta.hits.iter().any(|hit| hit.id == alpha.id));
}
