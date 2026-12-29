// codechi:test zit
//! The deterministic strategy and every fallback path: provider failure, required mode,
//! the complete-source policy and invalid scores.

use super::support::{
    assert_fixed_reason_prefix, block, deterministic, fixture, marked_fallback, request, Behavior,
    TestScorer, NOW_MILLIS,
};

use context_distill_lib::{
    complete_content::ReferenceExpansionLimits,
    converter::ContextDistillConverter,
    distiller::ContextDistiller,
    input::DistillationInput,
    learned_evidence_compression::{
        compress, CompressionStatus, CompressionStrategy, PreservationPolicy,
    },
};

#[test]
fn deterministic_strategy_preserves_the_existing_context_distiller_output() {
    let value = fixture();
    assert_eq!(value.case_id, "p13-unicode-attributed-negation");
    let block = block(&value);
    let baseline = ContextDistiller::new(ReferenceExpansionLimits::new(8_388_608, 64)).distill(&DistillationInput::new(&block.text, ""),
        ContextDistillConverter::IntentSpanV23Attributed);
    let result = compress(&request(block, CompressionStrategy::Deterministic, 100), None, NOW_MILLIS, deterministic);
    assert_eq!(result.strategy_applied, CompressionStrategy::Deterministic);
    assert_eq!(result.blocks[0].text, baseline.ai_text);
    assert_eq!(result.tokenizer_budget_id, "whitespace-test-v1");
    assert_eq!(result.status, CompressionStatus::Compressed);
}

#[test]
fn learned_preferred_failure_uses_the_injected_deterministic_fallback() {
    let value = fixture();
    let result = compress(&request(block(&value), CompressionStrategy::LearnedPreferred, 5),
        Some(&TestScorer(Behavior::Failure)), NOW_MILLIS, marked_fallback);
    assert_eq!(result.strategy_applied, CompressionStrategy::Deterministic);
    assert_eq!(result.blocks[0].text, "deterministic fallback");
    assert_eq!(result.status, CompressionStatus::Compressed);
    assert!(result.reason.as_deref().unwrap_or_default().contains("provider failed"));
}

#[test]
fn learned_provider_failure_reason_has_fixed_prefix() {
    let value = fixture();
    let result = compress(&request(block(&value), CompressionStrategy::LearnedPreferred, 5),
        Some(&TestScorer(Behavior::Failure)), NOW_MILLIS, marked_fallback);
    assert_fixed_reason_prefix(result.reason.as_deref());
}

/// Fallback site: `score_llmlingua` returns Err (rust/src/learned_evidence_compression/compress.rs).
#[test]
fn learned_native_failure_reason_has_fixed_prefix() {
    let value = fixture();
    let result = compress(&request(block(&value), CompressionStrategy::LearnedPreferred, 5),
        Some(&TestScorer(Behavior::NativeFailure)), NOW_MILLIS, marked_fallback);
    assert_fixed_reason_prefix(result.reason.as_deref());
}

/// Fallback site: `llmlingua_project` rejects the native result (rust/src/learned_evidence_compression/compress.rs).
#[test]
fn learned_native_projection_failure_reason_has_fixed_prefix() {
    let value = fixture();
    let result = compress(&request(block(&value), CompressionStrategy::LearnedPreferred, 5),
        Some(&TestScorer(Behavior::NativeProjectionFailure)), NOW_MILLIS, marked_fallback);
    assert_fixed_reason_prefix(result.reason.as_deref());
}

#[test]
fn required_mode_cannot_silently_use_the_deterministic_callback() {
    let value = fixture();
    let original = block(&value);
    let result = compress(&request(original.clone(), CompressionStrategy::LearnedRequired, 5), None, NOW_MILLIS,
        marked_fallback);
    assert_eq!(result.status, CompressionStatus::Unavailable);
    assert_eq!(result.strategy_applied, CompressionStrategy::LearnedRequired);
    assert_eq!(result.blocks[0].text, original.text);
    assert_ne!(result.blocks[0].text, "deterministic fallback");
}

#[test]
fn complete_source_failure_policy_returns_exact_original_whitespace() {
    let value = fixture();
    let original = block(&value);
    for behavior in [Behavior::Failure, Behavior::NonFiniteScore] {
        let request = request(original.clone(), CompressionStrategy::LearnedPreferred, 2)
            .with_policy(PreservationPolicy::CompleteSourceOnFailure);
        let result = compress(&request, Some(&TestScorer(behavior)), NOW_MILLIS, marked_fallback);
        assert_eq!(result.status, CompressionStatus::CompressionSkipped);
        assert_eq!(result.strategy_applied, CompressionStrategy::Deterministic);
        assert_eq!(result.blocks[0].text.as_bytes(), original.text.as_bytes());
        assert!(result.blocks[0].text.ends_with("   \n"));
        assert_ne!(result.blocks[0].text, "deterministic fallback");
    }
}

#[test]
fn duplicate_indices_and_invalid_scores_are_rejected_before_retention() {
    let value = fixture();
    for behavior in [Behavior::DuplicateIndex, Behavior::NonFiniteScore] {
        let result = compress(&request(block(&value), CompressionStrategy::LearnedPreferred, 5),
            Some(&TestScorer(behavior)), NOW_MILLIS, marked_fallback);
        assert_eq!(result.strategy_applied, CompressionStrategy::Deterministic);
        assert_eq!(result.blocks[0].text, "deterministic fallback");
        assert!(result.reason.as_deref().unwrap_or_default().contains("invalid token-score"));
    }
}
