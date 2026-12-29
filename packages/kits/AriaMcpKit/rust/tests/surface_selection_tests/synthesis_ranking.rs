// codechi:test rit
//! Synthesis ranks an older query match above recent distractors.

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};

use super::contradictions_support::call;

#[test]
fn v2_synthesis_ranks_an_older_query_match_above_recent_distractors() {
    use locus_kit::provenance::Sensitivity;
    let registry = EstateRegistry::new_inmemory();
    // The semantic intake rider is mounted by mode-aware capture; legacy
    // `capture` intentionally bypasses that queue. Use a regular capture here
    // so the subsequent drain establishes actual BM25 evidence.
    let seed_regular = |content: &str| {
        use genius_locus_kit::WriteMode;
        use locus_kit::{drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};
        let mut frame = CaptureFrame::new(
            content, CaptureChannel::Typed, "q31-synthesis",
            LatticeAnchor::udc("004"), "aria-v2-tests", "test-model-v1",
        );
        frame.subject = Some(content.to_owned());
        frame.provenance_sensitivity = Sensitivity::Normal;
        registry.coord.lock().unwrap()
            .capture_with_mode(&registry.default.handle, frame, 1_700_000_000_123, WriteMode::Regular)
            .expect("q31 regular capture")
            .id
    };
    let relevant = seed_regular("Orchard radio calibration uses channel 17 and the amber coupler.");
    for index in 0..3 {
        seed_regular(&format!("Recent unrelated distractor {index}."));
    }
    registry.coord.lock().unwrap()
        .await_encode_drain(&registry.default.handle)
        .expect("synthesis fixture encode drain");
    {
        use genius_locus_kit::recall::{
            GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallEvidencePath,
            RecallFallbackPolicy, RecallOrigin,
        };
        use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
        let mut lexical_frame = RecallFrame::new(vec![Filter::Any(vec![
            Filter::ContentMatches("orchard".to_owned()),
            Filter::ContentMatches("radio".to_owned()),
            Filter::ContentMatches("calibration".to_owned()),
        ])]);
        lexical_frame.hydration_level = HydrationLevel::Full;
        lexical_frame.limit = Some(200);
        let coordinator = registry.coord.lock().unwrap();
        let lexical = coordinator.recall(
            &registry.default.handle, lexical_frame, 1_700_000_000_124,
        ).expect("direct synthesis lexical lane");
        assert!(lexical.iter().any(|row| row.id.eq_ignore_ascii_case(&relevant)),
            "direct lexical lane must retain the older query match: {lexical:?}");

        let mut scored_frame = RecallFrame::new(vec![]);
        scored_frame.hydration_level = HydrationLevel::Full;
        scored_frame.limit = Some(200);
        let scored = coordinator.recall_scored(
            &registry.default.handle,
            GLKRecallRequest::new(
                scored_frame, GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware,
                200, RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal,
            ).with_query_text("orchard radio calibration".to_owned()),
            1_700_000_000_124,
        ).expect("direct synthesis scored lane");
        let relevant_hit = scored.hits.iter().find(|hit| {
            hit.drawer.as_ref().is_some_and(|row| row.id.eq_ignore_ascii_case(&relevant))
        }).expect("direct scored lane must retain the older query match");
        assert!(relevant_hit.sources.contains(&RecallEvidencePath::CorpusBm25),
            "direct scored lane must carry BM25 evidence: {:?}", relevant_hit.sources);
    }
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let synthesized = call(&dispatcher, "moot_synthesize", serde_json::json!({
        "query":"orchard radio calibration", "limit":1
    }));
    assert_eq!(synthesized["result"]["isError"], false, "{synthesized}");
    let rows = synthesized["result"]["structuredContent"]["data"]["results"]
        .as_array().expect("typed synthesis results");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["memory_id"], relevant.to_lowercase(), "{synthesized}");
}
