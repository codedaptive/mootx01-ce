// codechi:test rit
use super::*;
use super::support::{capture, default_limits, open_estate, RecordingRefusingScorer, NOW};
use context_distill_lib::learned_evidence_compression::{CompressionStrategy, PreservationPolicy, TokenScorer};
use crate::DistilledRecallError;
use genius_locus_kit::coordinator::{EstateCoordinator, VerbDispatchError};
use genius_locus_kit::hydration_representation::estimated_token_count;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use std::sync::Arc;
use context_distill_lib::complete_content::ReferenceExpansionLimits;
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};

#[test]
fn learned_fallback_uses_v23_and_explicit_policies() {
    let (coord, h) = open_estate();
    let body = "  The reactor launch is approved only if the audit passes.\nSarah prefers October, not September.\n";
    let id = capture(&coord, &h, body);
    let limits = default_limits();
    let expected = context_distill_lib::distiller::ContextDistiller::new(limits)
        .distill_with_selection_budget(&context_distill_lib::input::DistillationInput::new(body, ""),
            context_distill_lib::converter::ContextDistillConverter::IntentSpanV23Attributed, true).ai_text;
    let mut input = DistilledRecallInput::new("reactor");
    assert_eq!(input.compression_work_limit, 16384);
    input.compression_strategy = CompressionStrategy::LearnedPreferred;
    let out = run_distilled_recall_with_compression(&input, &coord, &h, NOW + 1, limits, None).unwrap();
    assert_eq!(out.matches.iter().find(|m|m.id == id).unwrap().text, expected);
    assert_eq!(out.compression_results[0].strategy_applied, CompressionStrategy::Deterministic);
    let plain = run_distilled_recall(&DistilledRecallInput::new("reactor"), &coord, &h, NOW + 1, limits).unwrap();
    assert_eq!(plain.matches.iter().find(|m|m.id == id).unwrap().text, expected);
    assert!(plain.compression_results.is_empty());
    input.preservation_policy = PreservationPolicy::CompleteSourceOnFailure;
    let out = run_distilled_recall_with_compression(&input, &coord, &h, NOW + 1, limits, None).unwrap();
    assert_eq!(out.matches.iter().find(|m|m.id == id).unwrap().text, body);
    input.compression_strategy = CompressionStrategy::LearnedRequired;
    // context_distill_lib's no-scorer reason (compress.rs) is carried through.
    let err = run_distilled_recall_with_compression(&input, &coord, &h, NOW + 1, limits, None).unwrap_err();
    assert_eq!(err, DistilledRecallError::LearnedProviderUnavailable("learned provider unavailable".into()));
    assert_eq!(err.to_string(), "DistilledRecallError.learnedProviderUnavailable: learned provider unavailable");
}

// A GLK recall failure passes through unchanged: a coordinator that never
// opened the handle answers EstateNotOpen from recall_scored.
#[test]
fn glk_recall_error_passes_through_unchanged() {
    let (_opened, h) = open_estate();
    let expected = VerbDispatchError::EstateNotOpen { estate_uuid: h.estate_uuid };
    let err = run_distilled_recall(&DistilledRecallInput::new("reactor"), &EstateCoordinator::new(), &h,
        NOW + 1, default_limits()).unwrap_err();
    assert_eq!(err, DistilledRecallError::Recall(expected.clone()));
    assert_eq!(err.to_string(), expected.to_string());
}

// CK-DR-R1: hits hydrate the inline distilled rendering with a token count.
#[test]
fn distilled_rows_hydrate_rendering() {
    let (coord, h) = open_estate();
    let body = "The reactor schedule moved to March. Sarah approved the reactor plan. \
                The reactor uptime is twelve percent better.";
    let id = capture(&coord, &h, body);

    let out = run_distilled_recall(
        &DistilledRecallInput::new("reactor schedule"), &coord, &h, NOW + 1, default_limits())
        .expect("recall");
    let m = out.matches.iter().find(|m| m.id == id).expect("hit for the source row");
    // Inline rendering: text equals the converter's output for the body.
    assert_eq!(
        m.text,
        context_distill_lib::distiller::ContextDistiller::new(default_limits()).distill_with_selection_budget(
            &context_distill_lib::input::DistillationInput::new(body, ""),
            context_distill_lib::converter::ContextDistillConverter::IntentSpanV23Attributed, true).ai_text,
        "payload is the inline converter's rendering of the source body"
    );
    assert!(m.token_count > 0, "per-hit token count must be positive");
    assert_eq!(
        m.token_count,
        genius_locus_kit::hydration_representation::estimated_token_count(&m.text),
        "token_count must equal estimated_token_count for the rendered text"
    );
    assert!(!m.text.starts_with("[DIST|"));
}

// CK-DR-R2: ranking equivalence with the exact-search request.
#[test]
fn ranking_matches_exact_search() {
    let (coord, h) = open_estate();
    for body in [
        "The reactor schedule moved to March. Sarah approved the plan. Uptime improved.",
        "Vendor contracts were renewed yesterday. The vendor is in Geneva. Terms held.",
        "Travel policy updates landed. Flights require approval. Hotels are capped.",
    ] {
        capture(&coord, &h, body);
    }

    for query in ["reactor schedule", "vendor Geneva", "travel policy"] {
        let mut frame = RecallFrame::new(vec![Filter::CurrentlyBelieve]);
        frame.hydration_level = HydrationLevel::Full;
        frame.limit = Some(20);
        let request = GLKRecallRequest::new(
            frame,
            GLKRecallMode::UnionBest,
            GLKRecallScoring::MatrixAware,
            20,
            RecallFallbackPolicy::AllowDegraded,
            RecallOrigin::Internal,
        )
        .with_query_text(query.to_string())
        .with_door("recall_distilled")
        // Match the distilled recall request's disabled sub-span scoring.
        .with_sub_span_scoring(genius_locus_kit::recall::GLKSubSpanScoring::Off);
        let exact: Vec<String> = coord
            .recall_scored(&h, request, NOW + 1)
            .expect("exact search")
            .hits
            .iter()
            .filter_map(|hit| hit.drawer.as_ref().map(|d| d.id.clone()))
            .collect();

        let distilled = run_distilled_recall(
            &DistilledRecallInput::new(query), &coord, &h, NOW + 1, default_limits())
            .expect("distilled recall");
        let ids: Vec<String> = distilled.matches.iter().map(|m| m.id.clone()).collect();
        assert_eq!(ids, exact, "identical ranking for query {query}");
    }
}

// CK-DR-R4 (Swift twin CK-DR-4, emptyEstateReturnsEmpty): an unseeded estate,
// like the Swift fixture, returns no matches and Single discrimination.
// With no corpus, locus recall browses every live drawer regardless of query;
// seeding default wings would therefore return their hint drawers for any query.
#[test]
fn empty_estate_returns_empty() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let h = coord
        .open(store, OwnerCredentials::new("dr-tests"), 0, i64::MAX)
        .expect("open");
    let out = run_distilled_recall(
        &DistilledRecallInput::new("anything"), &coord, &h, NOW + 1, default_limits())
        .expect("recall");
    assert!(
        out.matches.is_empty(),
        "empty estate must return no matches for \"anything\", got ids {:?}",
        out.matches.iter().map(|m| m.id.as_str()).collect::<Vec<_>>()
    );
    assert_eq!(out.discrimination, DistilledDiscriminationLevel::Single);

    let out2 = run_distilled_recall(
        &DistilledRecallInput::new("zzz-nonexistent-term-xyzzy"), &coord, &h, NOW + 1, default_limits())
        .expect("recall");
    assert!(
        out2.matches.is_empty(),
        "empty estate must return no matches for the nonexistent term, got ids {:?}",
        out2.matches.iter().map(|m| m.id.as_str()).collect::<Vec<_>>()
    );
    assert_eq!(out2.discrimination, DistilledDiscriminationLevel::Single);
}

// Classifier vectors for the thresholds in classify_distilled_discrimination.
#[test]
fn discrimination_classifier_thresholds() {
    use DistilledDiscriminationLevel as L;
    assert_eq!(classify_distilled_discrimination(&[]), L::Single);
    assert_eq!(classify_distilled_discrimination(&[1.0]), L::Single);
    assert_eq!(classify_distilled_discrimination(&[1.0, 0.5]), L::High);
    assert_eq!(classify_distilled_discrimination(&[1.0, 0.99, 0.98]), L::Low);
    assert_eq!(classify_distilled_discrimination(&[1.0, 0.9, 0.5]), L::Medium);
}

// CK-DR-R5: per-match token_count and original_token_count equal the
// estimator over the distilled text and the captured body. Only captured
// ids are checked, so seeded system drawers cannot interfere.
#[test]
fn per_match_token_counts_equal_estimator() {
    let (coord, h) = open_estate();
    let bodies = [
        "The economics meeting covered the quarterly forecast and revenue targets.",
        "Infrastructure costs rose by twelve percent. The vendor adjusted rates.",
        "Team velocity metrics improved across all product areas this quarter.",
    ];
    let mut body_by_id: std::collections::HashMap<String, &str> =
        std::collections::HashMap::new();
    for body in bodies {
        let id = capture(&coord, &h, body);
        body_by_id.insert(id, body);
    }

    let out = run_distilled_recall(
        &DistilledRecallInput::new("economics quarterly"),
        &coord,
        &h,
        NOW + 1,
        default_limits(),
    )
    .expect("recall");

    let mut checked = 0;
    for m in &out.matches {
        let Some(body) = body_by_id.get(&m.id) else { continue };
        checked += 1;
        assert_eq!(
            m.original_token_count,
            estimated_token_count(body),
            "original_token_count must equal the estimator over the captured body"
        );
        assert_eq!(
            m.token_count,
            estimated_token_count(&m.text),
            "token_count must equal the estimator over the distilled text"
        );
    }
    assert!(checked >= 1, "at least one captured record must come back");
}

// Learned entry point: the caller clock reaches the scorer deadline and
// non-default limits are accepted. The scorer is reached only when the body
// is above the target, so the body is long and the target is 4. v23 does
// not read ReferenceExpansionLimits, so this test cannot observe their
// effect on the output. It checks that the entry point accepts non-default
// bounds, that the scorer is invoked with `now + 30_000` for each of two
// distinct clocks, and that the fallback is the v23 rendering.
#[test]
fn learned_entry_point_forwards_caller_clock_and_accepts_limits() {
    let (coord, h) = open_estate();
    let body = "The reactor commissioning review covered the containment shell, the cooling loop, \
                the control room staffing plan, the vendor schedule for the turbine hall, the audit \
                findings from the spring inspection, and the budget assumptions for the next two \
                fiscal years, with the operator sign-off recorded on the final page.";
    let id = capture(&coord, &h, body);
    let non_default = ReferenceExpansionLimits::new(4_096, 3);
    let expected = context_distill_lib::distiller::ContextDistiller::new(non_default)
        .distill_with_selection_budget(
            &context_distill_lib::input::DistillationInput::new(body, ""),
            context_distill_lib::converter::ContextDistillConverter::IntentSpanV23Attributed, true)
        .ai_text;
    let input = DistilledRecallInput::new("reactor")
        .with_compression(CompressionStrategy::LearnedPreferred, 4, PreservationPolicy::Bounded);
    // Two distinct clocks. Each run gets a fresh recorder, so requests are not mixed.
    for now in [NOW + 1, NOW + 9_000_000] {
        let scorer = RecordingRefusingScorer::default();
        let out = run_distilled_recall_with_compression(
            &input, &coord, &h, now, non_default, Some(&scorer as &dyn TokenScorer))
            .expect("recall");
        let requests: Vec<(String, i64)> = scorer.requests.lock().expect("recorder lock").clone();
        assert!(!requests.is_empty(), "the scorer must be invoked for a body above the target");
        assert!(requests.iter().any(|(block_id, _)| block_id == &id),
            "the captured drawer must reach the scorer");
        for (_, deadline) in &requests {
            assert_eq!(*deadline, now + 30_000, "scorer deadline must be the caller's now plus 30 seconds");
        }
        let m = out.matches.iter().find(|m| m.id == id).expect("hit for the source row");
        assert_eq!(m.text, expected, "fallback payload is the whole-document v23 rendering");
        let receipt = out.compression_results.iter()
            .find(|r| r.blocks.first().map(|b| b.source_id.as_str()) == Some(id.as_str()))
            .expect("receipt for the captured drawer");
        assert_eq!(receipt.strategy_applied, CompressionStrategy::Deterministic);
    }
}
