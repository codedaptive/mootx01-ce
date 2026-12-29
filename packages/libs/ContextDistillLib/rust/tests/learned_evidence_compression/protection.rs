// codechi:test zit
//! Protected evidence: source alignment, budget overflow, derived protection and recall
//! of authored answers.

use super::support::{
    block, deterministic, fixture, marked_fallback, request, source_span, whitespace_token_spans,
    Behavior, TestScorer, NOW_MILLIS,
};

use context_distill_lib::learned_evidence_compression::{
    compress, AttributedEvidenceBlock, CompressionRequest, CompressionStatus, CompressionStrategy,
    PreservationPolicy,
};

#[test]
fn protected_evidence_survives_with_source_scalar_byte_and_word_alignment() {
    let value = fixture();
    let input = block(&value);
    let result = compress(&request(input.clone(), CompressionStrategy::LearnedPreferred, 11),
        Some(&TestScorer(Behavior::Protected)), NOW_MILLIS, deterministic);
    let rendered = &result.blocks[0];
    assert_eq!(result.status, CompressionStatus::Compressed);
    assert!(result.actual_tokens <= result.requested_tokens);
    assert_eq!(rendered.attribution, value.attribution);
    for protected in &value.protected_text { assert!(rendered.text.contains(protected), "lost {protected}"); }
    assert!(whitespace_token_spans(&rendered.text).len() < whitespace_token_spans(&input.text).len());

    let retained = result.retained_original_spans.get(&value.source_id).expect("retained source offsets");
    for span in retained {
        assert_eq!(span.start_utf8_byte, input.text.char_indices().nth(span.start_scalar).map(|row| row.0).unwrap_or(input.text.len()));
        assert_eq!(span.end_utf8_byte, input.text.char_indices().nth(span.end_scalar).map(|row| row.0).unwrap_or(input.text.len()));
    }
    let zoe = source_span(&input.text, "Zoë");
    assert_eq!((zoe.start_scalar, zoe.end_scalar, zoe.start_utf8_byte, zoe.end_utf8_byte), (0, 3, 0, 4));
    assert!(retained.contains(&zoe));
}

#[test]
fn protected_content_budget_overflow_is_reported_without_dropping_evidence() {
    let value = fixture();
    let result = compress(&request(block(&value), CompressionStrategy::LearnedPreferred, 1),
        Some(&TestScorer(Behavior::Protected)), NOW_MILLIS, deterministic);
    assert_eq!(result.status, CompressionStatus::BudgetUnmet);
    assert_eq!(result.requested_tokens, 1);
    assert!(result.actual_tokens > result.requested_tokens);
    for protected in &value.protected_text { assert!(result.blocks[0].text.contains(protected)); }
    assert!(result.blocks[0].text.contains("not"));
}

#[test]
fn source_consumer_derives_protection_without_injected_fixture_spans() {
    let value=fixture();
    let block=AttributedEvidenceBlock::new(&value.source_id,&value.source_revision,&value.text,
        &value.attribution,context_distill_lib::learned_evidence_compression::source_protection_spans(&value.text));
    let result=compress(&request(block.clone(),CompressionStrategy::LearnedPreferred,10),
        Some(&TestScorer(Behavior::Protected)),NOW_MILLIS,deterministic);
    for protected in &value.protected_text {assert!(result.blocks[0].text.contains(protected));}
    assert_eq!(result.actual_tokens,whitespace_token_spans(&result.blocks[0].text).len());
    assert!(result.status==CompressionStatus::BudgetUnmet || result.actual_tokens<=result.requested_tokens);
    let refused=compress(&request(block,CompressionStrategy::LearnedRequired,10)
        .with_policy(PreservationPolicy::CompleteSourceOnFailure),None,NOW_MILLIS,deterministic);
    assert_eq!(refused.status,CompressionStatus::Unavailable);
}

#[test]
fn recall_preserves_complete_authored_answers_even_when_model_prefers_distractors() {
    let fixtures:serde_json::Value=serde_json::from_str(include_str!(
        "../../../../../kits/FactExtractionKit/Tests/Conformance/working_fact_recipes_v1.json")).unwrap();
    let selected=["first_person_birthday","first_person_employer","first_person_milk_choice",
        "first_person_location","late_birthday","middle_preference","unicode_name",
        "spanish_birthday","french_employer","multiple_shapes_one_source","negated_employer","negated_birthday"];
    let mut tested=0;
    for case in fixtures["cases"].as_array().unwrap() {
        let id=case["id"].as_str().unwrap();if !selected.contains(&id) {continue;}tested+=1;
        let original=case["source"].as_str().unwrap();
        let suffix="background discussion about unrelated scenery and weather. ".repeat(40);
        let text=if original.contains("user:") {format!("{original}\nassistant: {suffix}")}
            else {format!("{original}\n{suffix}")};
        let block=AttributedEvidenceBlock::new(id,"fixture-v1",&text,id,vec![]);
        let request=CompressionRequest::new(vec![block],CompressionStrategy::LearnedRequired,128,
            "unicode-whitespace-with-separators-v1",4096).with_query(case["query"].as_str().unwrap());
        let result=compress(&request,Some(&TestScorer(Behavior::Adversarial)),NOW_MILLIS,marked_fallback);
        assert_eq!(result.status,CompressionStatus::Compressed,"{id}: {:?}",result.reason);
        let rendered=&result.blocks[0].text;
        if id.starts_with("negated_") {
            assert!(rendered.contains(original),"{id}: lost complete negated assertion: {rendered}");
        } else {
            for fact in case["expectedFacts"].as_array().unwrap() {
                let evidence=fact["evidence"].as_str().unwrap();
                assert!(rendered.contains(evidence),"{id}: lost answer {evidence}: {rendered}");
            }
        }
        assert!(result.actual_tokens<=128);assert!(rendered.len()<text.len());
    }
    assert_eq!(tested,selected.len());
}

#[test]
fn terse_choice_keeps_role_polarity_and_exact_unicode_whitespace() {
    let source=format!("assistant: hot or iced, whole milk or oat milk?\nuser: iced.\t i prefer whole milk\nassistant: {}",
        "other options and promotional suggestions. ".repeat(80));
    let block=AttributedEvidenceBlock::new("choice","v1",&source,"conversation",vec![]);
    let result=compress(&CompressionRequest::new(vec![block],CompressionStrategy::LearnedRequired,32,
        "unicode-whitespace-with-separators-v1",4096).with_query("What did I order?"),
        Some(&TestScorer(Behavior::Adversarial)),NOW_MILLIS,marked_fallback);
    assert_eq!(result.status,CompressionStatus::Compressed);
    assert!(result.blocks[0].text.contains("user: iced.\t i prefer whole milk"));
    assert!(result.actual_tokens<=32);
}
