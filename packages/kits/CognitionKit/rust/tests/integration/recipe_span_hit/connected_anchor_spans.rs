//! Connected recall keeps the anchor's span and invents none for a walk-only row.

use cognition_kit::connected_recall::run_connected_recall;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::filter::{Filter, HydrationLevel, Ordering as RecallOrdering, RecallFrame};

use super::support::{assert_target_span, Fixture, NOW, QUERY};

#[test]
fn connected_anchor_and_walk_only_spans_join_glk_graph_and_synapse() {
    let fx = Fixture::new(false);
    // GLK's initial graph expansion sees one hop. The terminal is two hops
    // away, so only ConnectedRecall's real random walk can add it.
    fx.connect(&fx.target, &fx.bridge);
    fx.connect(&fx.bridge, &fx.walk);
    // Match the real recipe's anchor request AFTER graph seeding. A terminal
    // already returned by this grab would not prove walk-only projection.
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    frame.limit = Some(20);
    frame.ordering = RecallOrdering::ByEventTimeDesc;
    frame.trace_limit = Some(20);
    let mut request = GLKRecallRequest::new(frame, GLKRecallMode::UnionBest,
        GLKRecallScoring::Raw, 20, RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal)
        .with_query_text(QUERY).with_door("recall_connected");
    request.trace_limit = Some(20);
    let anchors = fx.coord.recall_scored(&fx.handle, request, NOW + 2_000)
        .expect("real pre-recipe anchor control");
    assert!(anchors.hits.iter().any(|h| h.id == fx.target.id), "the target really anchors the walk");
    assert!(!anchors.hits.iter().any(|h| h.id == fx.walk.id), "the terminal must join only through diffusion");
    let out = run_connected_recall(&fx.coord, &fx.handle, QUERY, "ops", Filter::Unconfirmed,
        20, 4_000, NOW + 2_000).expect("real connected recipe");
    let anchor = out.iter().find(|m| m.id == fx.target.id).expect("anchor row");
    assert!(anchor.source == "anchor" || anchor.source == "both");
    assert_target_span(&anchor.span_hit, &fx.target.id, 2);
    let walk = out.iter().find(|m| m.id == fx.walk.id).expect("two-hop walk-only row");
    assert_eq!(walk.source, "walk");
    assert_eq!(walk.content, fx.walk.content);
    assert!(walk.span_hit.is_none(), "stored vectors alone do not invent recall-hit evidence for a walk-only row");
}
