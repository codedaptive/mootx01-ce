// codechi:test rit
use fact_extraction_kit::*;
use fact_extraction_kit_providers::{tiny_fact_template_adapter::TinyFactTemplateAdapter};
use serde_json::Value;

#[test]
fn shared_native_values_and_locomo() {
    let fixture:Value=serde_json::from_str(include_str!("../../../Tests/Conformance/native_fact_values_v2.json")).unwrap();
    let cases=fixture["cases"].as_array().unwrap();assert_eq!(cases.len(),49);
    for row in cases {
        let id=row["id"].as_str().unwrap();let source=row["source"].as_str().unwrap();
        let mut request=ShapedFactRequest::new(FactExtractionRequest {source_id:id.into(),source_digest:"fixture-digest".into(),source_text:source.into(),
            eligible_source_spans:vec![FactSourceSpan {start:0,end:source.chars().count(),start_utf8_byte:0,end_utf8_byte:source.len()}],maximum_facts:8},
            FactSourceRevision {estate_id:"fixture".into(),source_id:id.into(),content_digest:"fixture-digest".into(),context_revision:"1".into()},
            vec![row["shape"].as_str().unwrap().into()],FactWorkBudget {maximum_input_tokens:6144,maximum_chunks:1,maximum_facts:8,deadline_unix_milliseconds:None});
        request.attribution=row["attribution"].as_str().map(str::to_owned);request.source_context=row["context"].as_str().map(str::to_owned);
        let spec=FactExtractorModelSpec {provider_id:"fixture".into(),model_id:"native-values".into(),model_version:"2".into(),
            schema_version:"typed-kgfacts-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:20000,maximum_facts_per_source:8};
        let tiny_raw=row["output"].to_string();
        let adapters:Vec<Box<dyn ShapedFactExtractor>>=vec![Box::new(TinyFactTemplateAdapter::new(spec.clone(),move |_,_|Ok(tiny_raw.clone())))];
        let expected=row["expected"].as_array().unwrap();let all_candidates_valid=row["complete"].as_bool().unwrap();
        for adapter in adapters {
            let result=adapter.extract_shaped(&request);
            if row["throws"].as_bool()==Some(true) {assert!(result.is_err(),"{id}");continue;}
            let result=result.unwrap_or_else(|error|panic!("{id}: {error}"));
            assert_eq!(result.response.candidates,result.canonical_candidates.iter().map(|item|item.candidate.clone()).collect::<Vec<_>>(),"{id}: typed response must contain only canonical survivors");
            let grounded=FactGroundingValidator::validate(&result.response,&request.request,source,&spec);
            assert_eq!(grounded.accepted.len(),expected.len(),"{id}");
            for fact in &grounded.accepted {
                assert_eq!(&source.as_bytes()[fact.evidence_span.start_utf8_byte..fact.evidence_span.end_utf8_byte],fact.evidence_quote.as_bytes(),"{id}");
            }
            assert_eq!(result.canonical_candidates.len(),expected.len(),"{id}: {:?}",result.rejected_reasons);
            let omitted=row["output"].as_object().is_some_and(|object|object.is_empty());
            assert_eq!(result.coverage.complete,!omitted,"{id}");
            if omitted {
                assert_eq!(result.outcome,ShapedFactOutcome::Partial,"{id}");
                assert!(result.coverage.covered_spans_by_shape.is_empty(),"{id}");
                assert!(result.stop_reason.as_deref().is_some_and(|reason|reason.contains("omitted required relations")),"{id}");
            }
            if !all_candidates_valid {assert!(!result.rejected_reasons.is_empty(),"{id}");}
            if expected.is_empty()&&!omitted {assert_eq!(result.outcome,if all_candidates_valid {ShapedFactOutcome::CompleteEmpty}else{ShapedFactOutcome::Rejected},"{id}");}
            if !expected.is_empty() {assert_eq!(result.outcome,ShapedFactOutcome::CompleteWithResults,"{id}");}
            for (actual,wanted) in result.canonical_candidates.iter().zip(expected) {
                assert_eq!(actual.candidate.subject,wanted["subject"].as_str().unwrap(),"{id}");
                assert_eq!(actual.candidate.predicate,wanted["predicate"].as_str().unwrap(),"{id}");
                assert_eq!(actual.candidate.object,wanted["object"].as_str().unwrap(),"{id}");
                assert_eq!(actual.candidate.evidence_quote,wanted["evidence"].as_str().unwrap(),"{id}");
                assert!(source.contains(&actual.candidate.evidence_quote),"{id}");
                assert!(actual.candidate.evidence_quote.chars().count()<=FactGroundingValidator::MAXIMUM_EVIDENCE_CHARACTERS,"{id}");
                assert_eq!(actual.candidate.assertion_kind,FactAssertionKind::Asserted,"{id}");
                assert_eq!(actual.canonical_value.normalized_value,wanted["normalized"].as_str().unwrap(),"{id}");
                assert_eq!(serde_json::to_value(actual.canonical_value.polarity).unwrap(),wanted["polarity"],"{id}");
                assert_eq!(serde_json::to_value(actual.canonical_value.modality).unwrap(),wanted["modality"],"{id}");
                assert_eq!(actual.canonical_value.attribution,wanted["attribution"].as_str().map(str::to_owned),"{id}");
            }
        }
    }
}

#[test]
fn tiny_complete_generic_clauses_preserve_actor_and_study_status() {
    let cases = [
        ("ongoing", "My nephew Caleb Hudson is working on his PhD.", "Caleb Hudson", "is working on his PhD", true),
        ("appositive", "My niece, Ariana Blake, has a Bachelor's degree.", "Ariana Blake", "has a Bachelor's degree", true),
        ("direct", "Ariana Blake has a Bachelor's degree.", "Ariana Blake", "has a Bachelor's degree", true),
        ("literal-speaker", "User: My niece, Ariana Blake, has a Bachelor's degree.", "Ariana Blake", "has a Bachelor's degree", true),
        ("requested-speaker", "User: My niece, Ariana Blake, has a Bachelor's degree.", "Ariana Blake", "has a Bachelor's degree", true),
        ("conflicting-speaker", "User: My niece, Ariana Blake, has a Bachelor's degree.", "Ariana Blake", "has a Bachelor's degree", false),
        ("blank-speaker", "User: My niece, Ariana Blake, has a Bachelor's degree.", "Ariana Blake", "has a Bachelor's degree", true),
        ("missing-speaker", "My niece, Ariana Blake, has a Bachelor's degree.", "Ariana Blake", "has a Bachelor's degree", false),
        ("invented-award", "My nephew Caleb Hudson is working on his PhD.", "Caleb Hudson", "has a PhD", false),
        ("typed-invented-award", "My nephew Caleb Hudson is working on his PhD.", "Caleb Hudson", "PhD", false),
        ("wrong-actor", "Alice knows Bob has a Master's degree.", "Alice", "has a Master's degree", false),
        ("missing-separator", "Arianahas a Bachelor's degree.", "Ariana", "has a Bachelor's degree", false),
        ("two-candidate-clauses", "Caleb Hudson is working on his PhD. Alice said Caleb Hudson is working on his PhD.", "Caleb Hudson", "is working on his PhD", false),
        ("reported", "Alice said Caleb Hudson is working on his PhD.", "Caleb Hudson", "is working on his PhD", false),
        ("hypothetical", "Imagine My nephew Caleb Hudson is working on his PhD.", "Caleb Hudson", "is working on his PhD", false),
        ("question", "My nephew Caleb Hudson is working on his PhD?", "Caleb Hudson", "is working on his PhD", false),
        ("negated", "My nephew Caleb Hudson is not working on his PhD.", "Caleb Hudson", "is working on his PhD", false),
        ("repeated", "My nephew Caleb Hudson is working on his PhD.\nMy nephew Caleb Hudson is working on his PhD.", "Caleb Hudson", "is working on his PhD", false),
        ("repeated-within-longer", "My nephew Caleb Hudson is working on his PhD. Caleb Hudson is working on his PhD.", "Caleb Hudson", "is working on his PhD", false),
        ("pronoun", "He is working on his PhD.", "Caleb Hudson", "is working on his PhD", false),
        ("qualified-tail", "Caleb Hudson is working on his PhD, according to an unconfirmed rumor.", "Caleb Hudson", "is working on his PhD", false),
    ];
    for (id, source, subject, value, accepted) in cases {
        let digest = SourceAttributionProof::digest_source(source);
        let mut request = ShapedFactRequest::new(FactExtractionRequest { source_id: id.into(), source_digest: digest.clone(),
            source_text: source.into(), eligible_source_spans: vec![FactSourceSpan { start: 0, end: source.chars().count(),
                start_utf8_byte: 0, end_utf8_byte: source.len() }], maximum_facts: 8 },
            FactSourceRevision { estate_id: "fixture".into(), source_id: id.into(), content_digest: digest, context_revision: "1".into() },
            vec![if id == "typed-invented-award" { "education".into() } else { "other".into() }], FactWorkBudget { maximum_input_tokens: 6144, maximum_chunks: 1, maximum_facts: 8, deadline_unix_milliseconds: None });
        request.attribution = match id {
            "requested-speaker" | "missing-speaker" => Some("User".into()),
            "conflicting-speaker" => Some("Assistant".into()),
            "blank-speaker" => Some("   ".into()),
            _ => None,
        };
        let spec = FactExtractorModelSpec { provider_id: "fixture".into(), model_id: "tiny".into(), model_version: "1".into(),
            schema_version: "typed-kgfacts-v1".into(), extractor_kind: FactExtractorKind::SpecializedModel,
            maximum_input_characters: 20000, maximum_facts_per_source: 8 };
        let raw = if id == "typed-invented-award" {
            serde_json::json!({"has_qualification": [{"person": subject, "qualification": value}], "schools": [], "study_subjects": []})
        } else { serde_json::json!({"other_fact": [{"person": subject, "fact": value}]}) }.to_string();
        let adapter = TinyFactTemplateAdapter::new(spec.clone(), move |_, _| Ok(raw.clone()));
        let result = adapter.extract_shaped(&request).unwrap();
        assert_eq!(result.canonical_candidates.len(), usize::from(accepted), "{id}: {:?}", result.rejected_reasons);
        let grounded = FactGroundingValidator::validate(&result.response, &request.request, source, &spec);
        assert_eq!(grounded.accepted.len(), usize::from(accepted), "{id}");
        if accepted {
            let fact = &result.canonical_candidates[0];
            assert_eq!(fact.candidate.subject, subject, "{id}");
            assert_eq!(fact.candidate.object, value, "{id}");
            assert_eq!(fact.candidate.evidence_quote, source, "{id}");
            assert_eq!(fact.candidate.predicate, "other_fact", "{id}");
            assert_eq!(fact.canonical_value.polarity, CanonicalFactPolarity::Positive, "{id}");
            assert_eq!(fact.canonical_value.modality, CanonicalFactModality::Factual, "{id}");
            assert_eq!(fact.canonical_value.attribution.as_deref(), source.starts_with("User:").then_some("User"), "{id}");
        } else {
            assert!(!result.rejected_reasons.is_empty(), "{id}");
        }
    }
}
