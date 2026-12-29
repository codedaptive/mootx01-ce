// codechi:test rit
use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{CrossEncoderEffort, CrossEncoderProfile, EncoderError, PairScorer, RerankDirective};
use genius_locus_kit::cross_encoder_stage::{CrossEncoderLimits, CrossEncoderReport, CrossEncoderStatus};
use genius_locus_kit::recall_settings::{CandidatePick, RecallSettings};

use super::support::{open_estate, request, NOW};

// ── director ─────────────────────────────────────────────────────────────────

struct CountingScorer {
    profile: CrossEncoderProfile,
    calls: Arc<Mutex<usize>>,
}

impl PairScorer for CountingScorer {
    fn profile(&self) -> &CrossEncoderProfile { &self.profile }
    fn backend(&self) -> &str { "counting" }
    fn score(&self, _query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        *self.calls.lock().unwrap() += 1;
        Ok(spans.iter().map(|s| (s.len() % 97) as f32).collect())
    }
}

#[test]
fn each_levels_limits_resolve_and_the_manifest_replaces_a_value_and_512_caps() {
    let (coord, h) = open_estate(0);
    let profile = CrossEncoderProfile::minilm_l6();
    for level in CrossEncoderEffort::ALL {
        assert_eq!(coord.provisioned_cross_encoder_limits(&h, &profile, level), CrossEncoderLimits::from_effort(level));
    }
    assert_eq!(CrossEncoderLimits::from_effort(CrossEncoderEffort::Low), CrossEncoderLimits::from_profile(&profile));
    coord.provision_cross_encoder_limits(&h, 40, 20, 2).unwrap();
    for level in CrossEncoderEffort::ALL {
        assert_eq!(coord.provisioned_cross_encoder_limits(&h, &profile, level), CrossEncoderLimits::new(40, 20, 2));
    }
    coord.provision_cross_encoder_limits(&h, 9_000, 600, 7).unwrap();
    assert_eq!(coord.provisioned_cross_encoder_limits(&h, &profile, CrossEncoderEffort::Ultra), CrossEncoderLimits::new(512, 512, 3));
}

#[test]
// slow: CrossEncoderEffort::High.pool() requires 150 candidates for its complete pool and 100-row head; medium and low run too.
fn an_applied_rerank_runs_the_levels_limits_and_reports_the_level_and_the_pick() {
    let (mut coord, h) = open_estate(CrossEncoderEffort::High.pool());
    let calls = Arc::new(Mutex::new(0usize));
    coord.register_pair_scorer(&h, Arc::new(CountingScorer { profile: CrossEncoderProfile::minilm_l6(), calls: Arc::clone(&calls) }));
    for (level, pick) in [(CrossEncoderEffort::Medium, CandidatePick::Score), (CrossEncoderEffort::High, CandidatePick::Legacy),
                          (CrossEncoderEffort::Low, CandidatePick::Score)] {
        coord.set_recall_settings(RecallSettings { effort: Some(level), candidate_pick: Some(pick) });
        let before = *calls.lock().unwrap();
        let result = coord.recall_scored(&h, request(Some(RerankDirective::apply(Some("effort")))), NOW + 1000).unwrap();
        let report = result.cross_encoder.clone().expect("report");
        assert_eq!(report.status, CrossEncoderStatus::Applied);
        assert_eq!((report.pool, report.head, report.spans), (level.pool(), level.head(), level.spans()), "{level:?}");
        assert_eq!(report.scored, level.head());
        assert_eq!(*calls.lock().unwrap() - before, level.head());
        assert_eq!(report.effort, Some(level));
        assert_eq!(report.candidate_pick, Some(pick));
        assert_eq!(result.hits.len(), 20);
    }
    let bypass = coord.recall_scored(&h, request(Some(RerankDirective::bypass(Some("off")))), NOW + 1000).unwrap();
    assert_eq!(bypass.cross_encoder.as_ref().and_then(|r| r.effort), None);
    assert_eq!(bypass.cross_encoder.as_ref().and_then(|r| r.candidate_pick), None);
    coord.set_recall_settings(RecallSettings { effort: Some(CrossEncoderEffort::Ultra), candidate_pick: Some(CandidatePick::Score) });
    let strict = coord.recall_scored(&h, request(Some(RerankDirective::strict_transcript(None))), NOW + 1000).unwrap();
    assert_eq!(strict.cross_encoder.as_ref().and_then(|r| r.effort), None);
}

#[test]
fn the_summary_line_prints_the_effort_and_the_pick_only_away_from_low_and_legacy() {
    let base = CrossEncoderReport {
        status: CrossEncoderStatus::Applied, requested: true, reason: None, profile_id: "p".into(),
        model_version: None, backend: Some("b".into()), pool: 50, head: 30, spans: 3, scored: 30,
        cold_load: false, stage_millis: None, strict_transcript: None, effort: None, candidate_pick: None,
    };
    assert_eq!(base.clone().with_setting(CrossEncoderEffort::Low, CandidatePick::Legacy).summary_line(), base.summary_line());
    assert_eq!(base.with_setting(CrossEncoderEffort::High, CandidatePick::Score).summary_line(),
        "cross_encoder: applied profile=p backend=b effort=high pick=score pool=50 head=30 scored=30");
}

/// Strict transcript keeps the profile's 50 / 30 / 3 whatever the setting and
/// a lowered manifest, as Swift does (the Rust director honoured the manifest
/// before the parity fix).
#[test]
fn strict_transcript_keeps_the_profile_limits_over_a_lowered_manifest() {
    // The director resolves the strict report only for a nonempty recall pool.
    let (mut coord, h) = open_estate(1);
    coord.provision_cross_encoder_limits(&h, 8, 4, 1).unwrap();
    coord.set_recall_settings(RecallSettings { effort: Some(CrossEncoderEffort::Ultra), candidate_pick: None });
    let result = coord.recall_scored(&h, request(Some(RerankDirective::strict_transcript(None))), NOW + 1000).unwrap();
    let report = result.cross_encoder.expect("report");
    assert_eq!((report.pool, report.head, report.spans), (50, 30, 3), "{report:?}");
}
