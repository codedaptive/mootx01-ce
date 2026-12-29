// codechi:test rit
use fact_extraction_kit::*;
use fact_extraction_kit_providers::FactJudgePackage;
use serde_json::Value;

use super::support::{digest, extractor, package, request, vector};

#[test]
fn every_extraction_case_stores_the_vector_facts_confidences_and_rejected_reasons() {
    for case in vector()["extraction_cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut judge = None;
        if case["judge"].as_bool().unwrap() {
            let mut package_case = serde_json::json!({});
            if let Some(table) = case.get("table") {
                package_case["table"] = table.clone();
            }
            let root = package(&package_case);
            judge = Some(FactJudgePackage::load(&root, &digest()).unwrap().judge);
            std::fs::remove_dir_all(&root).unwrap();
        }
        let result = extractor(judge).extract_shaped(&request());
        if let Some(error) = case.get("error") {
            assert_eq!(error, "inference_failed", "{name}");
            assert!(matches!(result, Err(FactExtractionError::InferenceFailed(_))), "{name}: {result:?}");
            continue;
        }
        let mut result = result.unwrap();
        if let Some(floor) = case.get("floor").and_then(Value::as_f64) {
            result = apply_confidence_floor(validated_confidence_floor(floor).unwrap(), &result);
        }
        let stored: Vec<Value> = result
            .canonical_candidates
            .iter()
            .map(|c| {
                let p = c.canonical_value.template_payload.as_ref().unwrap();
                assert_eq!(p.confidence, Some(c.candidate.confidence), "{name}");
                serde_json::json!({"template": p.template, "fields": p.fields, "confidence": p.confidence,
                                   "finder_confidence": p.finder_confidence})
            })
            .collect();
        // The vector writes 1 for 1.0; numbers compare as f64.
        let expected: Vec<Value> = case["facts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                let mut f = f.clone();
                for key in ["confidence", "finder_confidence"] {
                    f[key] = serde_json::json!(f[key].as_f64());
                }
                f
            })
            .collect();
        assert_eq!(stored, expected, "{name}");
        let candidates: Vec<FactCandidate> = result.canonical_candidates.iter().map(|c| c.candidate.clone()).collect();
        assert_eq!(result.response.candidates, candidates, "{name}");
        assert_eq!(serde_json::to_value(&result.rejected_reasons).unwrap(), case["rejected_reasons"], "{name}");
        let outcome = match case["outcome"].as_str().unwrap() {
            "complete_with_results" => ShapedFactOutcome::CompleteWithResults,
            "rejected" => ShapedFactOutcome::Rejected,
            _ => ShapedFactOutcome::CompleteEmpty,
        };
        assert_eq!(result.outcome, outcome, "{name}");
    }
}

#[test]
fn the_floor_accepts_exactly_the_finite_values_in_the_unit_interval() {
    for case in vector()["floor_values"].as_array().unwrap() {
        let value = case["value"].as_f64().unwrap();
        let result = validated_confidence_floor(value);
        if case["valid"].as_bool().unwrap() {
            assert_eq!(result.unwrap(), value);
        } else {
            assert!(matches!(result, Err(FactExtractionError::InvalidRequest(_))), "{value}");
        }
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(validated_confidence_floor(bad).is_err());
    }
    assert_eq!(DEFAULT_CONFIDENCE_FLOOR, 0.0);
}

#[test]
fn the_floor_drops_untyped_candidates_below_it_with_one_reason_each() {
    for case in vector()["response_floor_cases"].as_array().unwrap() {
        let candidates = case["confidences"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| FactCandidate {
                source_attribution_proof: None, subject: "s".into(), predicate: "p".into(), object: "o".into(),
                evidence_quote: "q".into(), confidence: c.as_f64().unwrap(),
                assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![],
            })
            .collect();
        let response = FactExtractionResponse {
            source_digest: "d".into(), provider_id: "p".into(), model_id: "m".into(), model_version: "1".into(),
            schema_version: "1".into(), candidates,
        };
        let (kept, rejected) = apply_confidence_floor_to_response(case["floor"].as_f64().unwrap(), &response);
        let kept: Vec<f64> = kept.candidates.iter().map(|c| c.confidence).collect();
        let expected: Vec<f64> = case["kept"].as_array().unwrap().iter().map(|c| c.as_f64().unwrap()).collect();
        assert_eq!(kept, expected, "{}", case["name"]);
        assert_eq!(rejected, vec![BELOW_FLOOR_REASON.to_owned(); case["below_floor"].as_u64().unwrap() as usize]);
    }
}
