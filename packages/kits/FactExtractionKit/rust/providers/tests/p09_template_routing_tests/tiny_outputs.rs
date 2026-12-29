// codechi:test rit
use fact_extraction_kit::*;
use fact_extraction_kit_providers::tiny_fact_template_adapter::TinyFactTemplateAdapter;

#[test]
fn successful_raw_generation_round_trips_without_an_error_envelope() {
    use model_runtime_kit::protocol::{read_frame, write_frame, WorkerResponse};
    let response = WorkerResponse::raw_success(42, "{\"birthday_on\":[]}".into());
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &response).unwrap();
    let received: WorkerResponse = read_frame(&mut std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(received.request_id, 42);
    assert_eq!(received.raw_output.as_deref(), Some("{\"birthday_on\":[]}"));
    assert!(received.result.is_none() && received.error.is_none() && received.error_code.is_none());
}

#[test]
fn tiny_placeholders_and_omitted_relations_never_claim_empty_success() {
    let source="Jack's birthday is June 20.";
    let request=ShapedFactRequest::new(FactExtractionRequest {source_id:"source".into(),source_digest:"digest".into(),
        source_text:source.into(),eligible_source_spans:vec![FactSourceSpan {start:0,end:source.len(),start_utf8_byte:0,end_utf8_byte:source.len()}],maximum_facts:8},
        FactSourceRevision {estate_id:"estate".into(),source_id:"source".into(),content_digest:"digest".into(),context_revision:"context".into()},
        vec!["birthday".into()],FactWorkBudget {maximum_input_tokens:6144,maximum_chunks:1,maximum_facts:8,deadline_unix_milliseconds:None});
    let make=|raw:&str| { let text=raw.to_owned(); TinyFactTemplateAdapter::new(FactExtractorModelSpec {
        provider_id:"fixture".into(),model_id:"tiny".into(),model_version:"fixture".into(),schema_version:"typed-kgfacts-v1".into(),
        extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:12000,maximum_facts_per_source:16},move |_,_|Ok(text.clone())) };
    let missing=make("{}").extract_shaped(&request).unwrap();
    assert!(!missing.coverage.complete);
    assert!(missing.coverage.covered_spans_by_shape.is_empty());
    assert_eq!(missing.coverage.unattempted_shape_ids,vec!["birthday"]);
    assert_eq!(missing.outcome,ShapedFactOutcome::Partial);
    assert_eq!(missing.rejected_reasons,vec!["missing_relation:birthday_on"]);
    let rejected=make(r#"{"birthday_on":[{"subject":"","object":"","evidence":"","assertionKind":"","polarity":"","modality":"","attribution":""}]}"#).extract_shaped(&request).unwrap();
    assert_eq!(rejected.outcome,ShapedFactOutcome::Rejected);
    assert_eq!(rejected.rejected_reasons,vec!["missing_required_verbatim_field"]);
    let complete=make(r#"{"birthday_on":[]}"#).extract_shaped(&request).unwrap();
    assert_eq!(complete.outcome,ShapedFactOutcome::CompleteEmpty); assert!(complete.coverage.complete);
    assert!(make(r#"{"invented":[]}"#).extract_shaped(&request).is_err());
}
