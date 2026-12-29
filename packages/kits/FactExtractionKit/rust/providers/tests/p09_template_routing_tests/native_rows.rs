// codechi:test rit
use fact_extraction_kit::*;
use fact_extraction_kit_providers::tiny_fact_template_adapter::TinyFactTemplateAdapter;

use super::support::{grouped_request, grouping_spec};

#[test]
fn native_absence_sentinels_preserve_complete_results() {
    let mut r=grouped_request(); r.shape_ids=vec!["birthday".into()];
    let valid=r#"{"person":"Jack","date":"June 20"}"#;
    for absent in [r#"{"person":"","date":""}"#] {
        for include_valid in [false,true] {
            let rows=if include_valid {format!("{valid},{absent}")} else {absent.to_owned()};
            let raw=format!("{{\"birthdays\":[{rows}]}}");
            let provider=TinyFactTemplateAdapter::new(grouping_spec(),move|_,_|Ok(raw.clone()));
            let result=provider.extract_shaped(&r).unwrap();
            assert_eq!(result.canonical_candidates.len(),if include_valid {1} else {0});
            assert_eq!(result.outcome,if include_valid {ShapedFactOutcome::CompleteWithResults} else {ShapedFactOutcome::CompleteEmpty});
            assert!(result.coverage.complete && result.rejected_reasons.is_empty());
            assert_eq!(result.coverage.covered_spans_by_shape["birthday"],r.request.eligible_source_spans);
            if include_valid {
                assert_eq!(result.canonical_candidates[0].candidate.subject,"Jack");
                assert_eq!(result.canonical_candidates[0].candidate.object,"June 20");
            }
        }
    }
}

#[test]
fn native_partial_and_wrong_type_rows_remain_rejected() {
    let mut r=grouped_request(); r.shape_ids=vec!["birthday".into()];
    let valid=r#"{"person":"Jack","date":"June 20"}"#;
    for invalid in [r#"{"person":"Jack","date":""}"#,
                    r#"{"person":"","date":"June 20"}"#,
                    r#"{"person":"Jack","date":null}"#,
                    r#"{"person":null,"date":"June 20"}"#,
                    r#"{"person":false,"date":""}"#,
                    r#"{"person":"","date":0}"#,
                    r#"{"person":[],"date":""}"#,
                    r#"{"person":"","date":{}}"#,
                    r#"{"person":" ","date":" "}"#,
                    r#"{"person":"verbatim-string","date":"verbatim-string"}"#,
                    r#"{"person":null,"date":null}"#,
                    r#"{"person":"","date":null}"#,
                    r#"{"person":null,"date":""}"#] {
        for include_valid in [false,true] {
            let rows=if include_valid {format!("{valid},{invalid}")} else {invalid.to_owned()};
            let raw=format!("{{\"birthdays\":[{rows}]}}");
            let provider=TinyFactTemplateAdapter::new(grouping_spec(),move|_,_|Ok(raw.clone()));
            let result=provider.extract_shaped(&r).unwrap();
            assert_eq!(result.canonical_candidates.len(),if include_valid {1} else {0});
            assert_eq!(result.outcome,if include_valid {ShapedFactOutcome::CompleteWithResults} else {ShapedFactOutcome::Rejected});
            assert!(result.coverage.complete && !result.rejected_reasons.is_empty());
            assert_eq!(result.coverage.covered_spans_by_shape["birthday"],r.request.eligible_source_spans);
            if include_valid {
                assert_eq!(result.canonical_candidates[0].candidate.subject,"Jack");
                assert_eq!(result.canonical_candidates[0].candidate.object,"June 20");
                let evidence=&result.canonical_candidates[0].candidate.evidence_quote;
                assert!(r.request.source_text.contains(evidence));
                assert!(evidence.contains("Jack's birthday is June 20."));
            }
        }
    }
}

#[test]
fn invalid_response_envelopes_still_fail() {
    let mut r=grouped_request(); r.shape_ids=vec!["birthday".into()];
    for raw in [r#"{"birthdays":null}"#,r#"{"birthdays":{}}"#,r#"{"unknown":[]}"#] {
        let provider=TinyFactTemplateAdapter::new(grouping_spec(),move|_,_|Ok(raw.to_owned()));
        assert!(matches!(provider.extract_shaped(&r),Err(FactExtractionError::MalformedResponse(_))));
    }
}

#[test]
fn malformed_sibling_rows_and_duplicates_do_not_discard_valid_facts_at_budget() {
    let mut r=grouped_request();r.shape_ids=vec!["birthday".into()];r.request.maximum_facts=1;r.work_budget.maximum_facts=1;
    let valid=r#"{"person":"Jack","date":"June 20"}"#;
    for invalid in ["null","false","0",r#""unexpected""#,"[]",
                    r#"{"person":"Jack"}"#,r#"{"person":"Jack","date":"June 20","unknown":""}"#] {
        let raw=format!("{{\"birthdays\":[{invalid},{valid},{invalid},{valid}]}}");
        let provider=TinyFactTemplateAdapter::new(grouping_spec(),move|_,_|Ok(raw.clone()));
        let result=provider.extract_shaped(&r).unwrap();
        assert!(result.coverage.complete);assert_eq!(result.outcome,ShapedFactOutcome::CompleteWithResults);
        assert_eq!(result.canonical_candidates.len(),1);assert_eq!(result.canonical_candidates[0].candidate.subject,"Jack");
        assert_eq!(result.canonical_candidates[0].candidate.object,"June 20");
        assert_eq!(result.rejected_reasons.iter().filter(|reason|reason.as_str()=="malformed_candidate_fields").count(),2);
        assert!(result.rejected_reasons.contains(&"duplicate_model_candidate".into()));
    }
}
