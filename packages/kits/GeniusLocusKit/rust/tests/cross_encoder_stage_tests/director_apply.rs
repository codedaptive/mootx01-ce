// codechi:test rit
// The director on the 200-drawer estate: None and bypass, apply, and the
// manifest limits.

use corpus_kit::encoder::{CrossEncoderEffort, CrossEncoderProfile, RerankDirective};
use genius_locus_kit::cross_encoder_stage::{CrossEncoderLimits, CrossEncoderStatus};

use super::open_estate;
use super::support::{ids, pool_page, request, FakePairScorer, NOW, QUERY};

// ── director ─────────────────────────────────────────────────────────────────

#[test]
// slow: no-rerank and bypass replies are compared on the unchanged shared 200-row golden-input estate.
fn none_is_byte_identical_and_bypass_only_attaches_a_report() {
    let (coord, h) = open_estate();
    let plain = coord.recall_scored(&h, request(20, Some(QUERY), None, None), NOW + 1000).unwrap();
    assert!(plain.hits.len() >= 20);
    assert!(plain.cross_encoder.is_none());
    let again = coord.recall_scored(&h, request(20, Some(QUERY), None, None), NOW + 1000).unwrap();
    assert_eq!(ids(&again), ids(&plain));
    let bypass = coord
        .recall_scored(&h, request(20, Some(QUERY), None, Some(RerankDirective::bypass(Some("strategy")))), NOW + 1000)
        .unwrap();
    assert_eq!(ids(&bypass), ids(&plain));
    let report = bypass.cross_encoder.as_ref().expect("report");
    assert_eq!(report.status, CrossEncoderStatus::Bypassed);
    assert!(!report.requested);
    assert_eq!(report.reason.as_deref(), Some("strategy"));
    assert_eq!(bypass.degraded_stages, plain.degraded_stages);
    assert_eq!(bypass.request.rerank_directive, Some(RerankDirective::bypass(Some("strategy"))));
}

#[test]
// slow: scorer application and order preservation use the shared 200-row golden-input estate and its real recall pool.
fn apply_reaches_the_scorer_reorders_within_the_pool_and_reports_applied() {
    let (mut coord, h) = open_estate();
    let wide = pool_page(&coord, &h);
    assert!(wide.hits.len() > 20);
    let favored_hit = &wide.hits[5];
    let favored_index_before = 5usize;
    let favored = favored_hit
        .drawer
        .as_ref()
        .unwrap()
        .content
        .split(' ')
        .find(|w| w.starts_with("tag"))
        .unwrap()
        .to_string();
    let (scorer, calls) = FakePairScorer::new(&favored, false);
    coord.register_pair_scorer(&h, scorer);

    let applied = coord
        .recall_scored(&h, request(20, Some(QUERY), None, Some(RerankDirective::apply(Some("explicit")))), NOW + 1000)
        .unwrap();
    let report = applied.cross_encoder.as_ref().expect("report");
    assert_eq!(report.status, CrossEncoderStatus::Applied);
    assert!(report.requested);
    assert_eq!(report.reason.as_deref(), Some("explicit"));
    assert_eq!(report.backend.as_deref(), Some("fake"));
    assert_eq!(report.profile_id, CrossEncoderProfile::minilm_l6().model_id);
    assert_eq!(report.model_version.as_deref(), Some("233902d25c440f23af6f7d6e94d2946bac0bee0a"));
    assert_eq!(report.pool, 50, "the pool is the manifest bound over the union of the lanes' winners");
    assert_eq!(report.head, 30usize.min(report.pool));
    assert_eq!(report.spans, 3);
    assert_eq!(report.scored, report.head);
    assert!(!report.cold_load);
    assert!(report.stage_millis.is_some());
    assert_eq!(applied.hits.len(), 20);
    assert_eq!(applied.request.limit, 20);
    // The favoured candidate carries the best logit, so the CrossRerank
    // formula leads with it.
    let favored_index_after = applied.hits.iter().position(|h| h.id == favored_hit.id).expect("favored stays");
    assert_eq!(favored_index_after, 0);
    assert!(favored_index_after < favored_index_before, "{favored_index_after} vs {favored_index_before}");
    // Every returned hit the classifier scored carries its logit as an atomic
    // column; the ranking score is the Ranker's, not a blend.
    let scored_hits: Vec<_> = applied.hits.iter().filter(|h| !h.score.cross.is_nan()).collect();
    assert!(!scored_hits.is_empty());
    assert!(scored_hits.iter().all(|h| (h.score.final_score - (1_000.0 + h.score.cross)).abs() < 1e-3),
        "CrossRerank scores a scored row as the offset plus its logit; got {:?}",
        applied.hits.iter().map(|h| (h.id.clone(), h.score.final_score, h.score.cross)).collect::<Vec<_>>());
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), report.head);
    assert!(calls.iter().all(|(q, spans)| q == QUERY && !spans.is_empty() && spans.len() <= 3));
    assert!(calls.iter().any(|(_, spans)| spans.iter().any(|s| s.contains(&favored))));
    // The full encoding is covered by `summary_line_encodes_all_applied_fields` in summary_line.rs.
}

#[test]
// slow: real recall from the shared 200-row golden-input estate exercises pool, head, and span clamps together.
fn manifest_limits_clamp_pool_head_and_spans() {
    let (mut coord, h) = open_estate();
    let profile = CrossEncoderProfile::minilm_l6();
    coord.provision_cross_encoder_limits(&h, 8, 4, 1).unwrap();
    assert_eq!(coord.provisioned_cross_encoder_limits(&h, &profile, CrossEncoderEffort::Low), CrossEncoderLimits::new(8, 4, 1));
    // The manifest may raise the pool and head up to the ceiling; spans
    // clamp to the profile.
    coord.provision_cross_encoder_limits(&h, 500, 400, 9).unwrap();
    assert_eq!(coord.provisioned_cross_encoder_limits(&h, &CrossEncoderProfile::minilm_l6(), CrossEncoderEffort::Low), CrossEncoderLimits::new(500, 400, 3));
    coord.provision_cross_encoder_limits(&h, 9_000, 9_000, 1).unwrap();
    assert_eq!(coord.provisioned_cross_encoder_limits(&h, &CrossEncoderProfile::minilm_l6(), CrossEncoderEffort::Low), CrossEncoderLimits::new(512, 512, 1));
    coord.provision_cross_encoder_limits(&h, 8, 4, 1).unwrap();
    let (scorer, calls) = FakePairScorer::new("none", false);
    coord.register_pair_scorer(&h, scorer);
    let applied = coord
        .recall_scored(&h, request(5, Some(QUERY), None, Some(RerankDirective::apply(None))), NOW + 1000)
        .unwrap();
    let report = applied.cross_encoder.as_ref().unwrap();
    assert_eq!(report.status, CrossEncoderStatus::Applied);
    assert_eq!((report.pool, report.head, report.spans), (8, 4, 1));
    assert_eq!(applied.hits.len(), 5);
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 4);
    assert!(calls.iter().all(|(_, spans)| spans.len() == 1));
}
