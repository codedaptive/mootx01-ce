// codechi:test rit
//! The standalone Arctic selector package's routing rule (`arctic_findings`):
//! the shared `Tests/Conformance/arctic_selector_policy_v1.json` vector, run by
//! both ports (Swift: `ArcticSelectorPolicyConformanceTests`).

use fact_extraction_kit::{FactExtractionError, FactTemplateFinding};
use fact_extraction_kit_providers::arctic_selector::arctic_findings;
use serde_json::Value;
use std::collections::BTreeMap;

#[test]
fn the_standalone_arctic_list_follows_the_shared_vector() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance/arctic_selector_policy_v1.json");
    let vector: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let cases = vector["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 10);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let categories: BTreeMap<String, f64> = serde_json::from_value(case["categories"].clone()).unwrap();
        let variants: BTreeMap<String, BTreeMap<String, f64>> = serde_json::from_value(case["variants"].clone()).unwrap();
        let top_k = case["top_k"].as_u64().map(|k| k as usize);
        let result = arctic_findings(&categories, &variants, case["threshold"].as_f64().unwrap(), top_k);
        if case["error"] == Value::Bool(true) {
            assert!(matches!(result, Err(FactExtractionError::InvalidRequest(_))), "{name}");
            continue;
        }
        let expected: Vec<FactTemplateFinding> = case["expected"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| FactTemplateFinding {
                template: e["template"].as_str().unwrap().into(),
                variant: e["variant"].as_str().map(Into::into),
                confidence: e["confidence"].as_f64().unwrap(),
            })
            .collect();
        assert_eq!(result.unwrap(), expected, "{name}");
    }
}
