use fact_extraction_kit_providers::gliclass_runtime::{label_pool, ClassTokenPooling, GliclassWindow};
use serde_json::Value;

use super::support::{conformance, package};

#[test]
fn pooling_vector() {
    let vector: Value =
        serde_json::from_slice(&std::fs::read(conformance().join("kgf_finders_v2.json")).unwrap()).unwrap();
    let dir = package(&[], "gliclass-onnx");
    let cases = vector["pooling"]["cases"].as_array().unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let member = case["member"].as_str().unwrap();
        let manifest = fact_extraction_kit_providers::GliclassMemberManifest::load(&dir.path().join(member), "gliclass-onnx")
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let pooling = manifest.shape().class_token_pooling;
        assert_eq!(pooling, serde_json::from_value::<ClassTokenPooling>(case["expected"]["class_token_pooling"].clone()).unwrap(), "{name}");
        let window = GliclassWindow {
            ids: serde_json::from_value(case["window"]["ids"].clone()).unwrap(),
            label_spans: serde_json::from_value(case["window"]["label_spans"].clone()).unwrap(),
            separator: serde_json::from_value(case["window"]["separator"].clone()).unwrap(),
        };
        let length = window.ids.len();
        let pool = label_pool(&window, pooling, length);
        let expected_pool: Vec<Vec<f32>> = serde_json::from_value(case["expected"]["pool"].clone()).unwrap();
        assert_eq!(pool.len(), window.label_spans.len() * length, "{name}");
        assert_eq!(pool.chunks_exact(length).map(|row| row.to_vec()).collect::<Vec<_>>(), expected_pool, "{name}");
        let hidden: Vec<Vec<f32>> = serde_json::from_value(case["hidden"].clone()).unwrap();
        let text: Vec<f32> = serde_json::from_value(case["text"].clone()).unwrap();
        assert_eq!(hidden.len(), length, "{name}");
        assert!(hidden.iter().all(|row| row.len() == text.len()), "{name}");
        let pooled: Vec<Vec<f32>> = pool.chunks_exact(length).map(|row| {
            (0..text.len()).map(|h| row.iter().zip(&hidden).map(|(weight, token)| weight * token[h]).sum()).collect()
        }).collect();
        let expected_pooled: Vec<Vec<f32>> = serde_json::from_value(case["expected"]["pooled"].clone()).unwrap();
        assert_eq!(pooled, expected_pooled, "{name}");
        let scores: Vec<f32> = pooled.iter().map(|row| row.iter().zip(&text).map(|(a, b)| a * b).sum()).collect();
        let expected_scores: Vec<f32> = serde_json::from_value(case["expected"]["scores"].clone()).unwrap();
        assert_eq!(scores, expected_scores, "{name}");
    }
}
