//! Distilled recall (default and learned fallback) and shaped session_hybrid keep the GLK and Synapse spans.

use std::collections::HashMap;

use cognition_kit::distilled_recall::{run_distilled_recall, DistilledRecallInput};
use cognition_kit::shaped_recall;
use context_distill_lib::complete_content::ReferenceExpansionLimits;
use context_distill_lib::learned_evidence_compression::{CompressionStrategy, PreservationPolicy};
use locus_kit::filter::Filter;

use super::support::{assert_target_span, Fixture, NOW, QUERY};

#[test]
fn distilled_default_and_learned_fallback_keep_glk_synapse_spans() {
    let fx = Fixture::new(false);
    for strategy in [CompressionStrategy::Deterministic, CompressionStrategy::LearnedPreferred] {
        let input = DistilledRecallInput::with_filter(QUERY, Filter::Unconfirmed)
            .with_compression(strategy, 64, PreservationPolicy::Bounded);
        let out = run_distilled_recall(&input, &fx.coord, &fx.handle, NOW + 2_000,
            ReferenceExpansionLimits::new(8_388_608, 64)).expect("real distilled recipe and converter");
        let target = out.matches.iter().find(|m| m.id == fx.target.id).expect("distilled target");
        assert_target_span(&target.span_hit, &fx.target.id, 2);
        assert_eq!(target.parent_node_id, fx.target.parent_node_id);
        let empty = out.matches.iter().find(|m| m.id == fx.no_span.id).expect("spanless distilled control");
        assert!(empty.span_hit.is_none());
    }
}

#[test]
fn shaped_session_hybrid_keeps_glk_synapse_spans_after_fusion() {
    let fx = Fixture::new(false);
    let out = shaped_recall::run(&fx.coord, &fx.handle, QUERY, "session_hybrid", Filter::Unconfirmed,
        10, NOW + 2_000, &HashMap::new(), None).expect("real Rust session_hybrid recipe");
    assert_eq!(out.applied_preset, "session_hybrid");
    let target = out.matches.iter().find(|m| m.id == fx.target.id).expect("fusion target");
    assert_target_span(&target.span_hit, &fx.target.id, 2);
    assert_eq!(target.content, fx.target.content);
    let empty = out.matches.iter().find(|m| m.id == fx.no_span.id).expect("spanless fusion control");
    assert!(empty.span_hit.is_none());
}
