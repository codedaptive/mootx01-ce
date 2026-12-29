use fact_extraction_kit_providers::test_support::OnnxSelectorFolder;
use fact_extraction_kit::{FactExtractionError, FactSpanListSelector, FactTemplateFinding};
use fact_extraction_kit_providers::OnnxArcticSelector;
use model_runtime_kit::RuntimeFailure;
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn load_refusals() {
    let runtime = onnx_runtime_lib::initialize(None).is_ok();
    let cases = [
        ("digest", RuntimeFailure::AssetMismatch, false),
        ("model_absent", RuntimeFailure::AssetMismatch, false),
        ("input_name", RuntimeFailure::AssetMismatch, true),
        ("output_name", RuntimeFailure::AssetMismatch, true),
        ("output_shape", RuntimeFailure::AssetMismatch, true),
    ];
    let mut failures = Vec::new();
    for (case, expected, needs_runtime) in cases {
        if needs_runtime && !runtime { println!("skip {case}: ONNX Runtime unavailable"); continue; }
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let mut f = OnnxSelectorFolder::default();
            match case {
                "input_name" => f.inputs[3] = "token_type_ids".into(),
                "output_name" => f.output = "different".into(),
                "output_shape" => f.shape = vec![1, 8],
                _ => (),
            }
            f.model = case != "model_absent";
            let written = f.write(dir.path());
            let digest = if case == "digest" { "0000000000000000000000000000000000000000000000000000000000000000" } else { &written };
            assert_eq!(OnnxArcticSelector::load(dir.path(), digest).err(), Some(expected), "{case}");
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn load_accepts_valid_packages() {
    if onnx_runtime_lib::initialize(None).is_err() { println!("skip load_accepts_valid_packages: ONNX Runtime unavailable"); return; }
    for tokenizer in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let digest = OnnxSelectorFolder::default().write(dir.path());
        if tokenizer { std::fs::write(dir.path().join("tokenizer.json"), b"ignored").unwrap(); }
        assert!(OnnxArcticSelector::load(dir.path(), &digest).is_ok(), "tokenizer={tokenizer}");
    }
}

#[test]
fn input_ids() {
    if onnx_runtime_lib::initialize(None).is_err() { println!("skip input_ids: ONNX Runtime unavailable"); return; }
    let dir = tempfile::tempdir().unwrap();
    let digest = OnnxSelectorFolder::default().write(dir.path());
    let selector = OnnxArcticSelector::load(dir.path(), &digest).unwrap();
    assert_eq!(selector.input_ids("hello world").unwrap(), vec![2, 4, 5, 3]);
}

#[test]
fn score_heads() {
    if onnx_runtime_lib::initialize(None).is_err() { println!("skip score_heads: ONNX Runtime unavailable"); return; }
    let mut failures = Vec::new();
    for case in ["fixture", "block order"] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let mut f = OnnxSelectorFolder::default();
            if case == "block order" {
                f.manifest["output"]["heads"] = json!([
                    {"name":"variant__birthday","width":2,"columns":[0,2]},
                    {"name":"categories","width":2,"columns":[2,4]},
                    {"name":"followup","width":3,"columns":[4,7]}
                ]);
                f.constants = vec![3.0, -3.0, 1.0, 2.0, 0.0, 1.0, 2.0];
            }
            let digest = f.write(dir.path());
            let loaded = OnnxArcticSelector::load(dir.path(), &digest);
            assert!(loaded.is_ok(), "{case}: load failed: {:?}", loaded.as_ref().err());
            let selector = loaded.unwrap();
            let scores = selector.score_heads("hello world").unwrap();
            let rows = [("categories", "age", 0.7310585786), ("categories", "birthday", 0.8807970780),
                ("followup", "no", 0.0900305732), ("followup", "yes", 0.2447284711), ("followup", "maybe", 0.6652409558),
                ("variant__birthday", "day", 0.9525741268), ("variant__birthday", "month", 0.0474258732)];
            assert_eq!(scores.len(), 3, "{case}");
            for (head, label, expected) in rows { assert!((scores[head][label] - expected).abs() < 0.001, "{case}: {head}/{label}: {}", scores[head][label]); }
            assert_eq!(scores["categories"].len(), 2, "{case}");
            assert_eq!(scores["followup"].len(), 3, "{case}");
            assert_eq!(scores["variant__birthday"].len(), 2, "{case}");
        });
        if result.is_err() { failures.push(case); } else { println!("passed row: {case}"); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn check_source_window() {
    if onnx_runtime_lib::initialize(None).is_err() { println!("skip check_source_window: ONNX Runtime unavailable"); return; }
    let dir = tempfile::tempdir().unwrap();
    let digest = OnnxSelectorFolder::default().write(dir.path());
    let selector = OnnxArcticSelector::load(dir.path(), &digest).unwrap();
    let refused = || Err(FactExtractionError::InvalidRequest("selector source exceeds 512 tokens".into()));
    let rows = [
        ("hello at limit", "hello", 510, "", 512, Ok(())),
        ("hello over limit", "hello", 511, "", 513, refused()),
        ("literal SEP at limit", "[SEP]", 170, "", 512, Ok(())),
        ("literal SEP over limit", "[SEP]", 170, " hello", 513, refused()),
    ];
    for (name, word, count, suffix, ids, expected) in rows {
        let text = vec![word; count].join(" ") + suffix;
        assert_eq!(selector.input_ids(&text).unwrap().len(), ids, "{name}: input ids");
        assert_eq!(selector.check_source_window(&text), expected, "{name}");
    }
}

#[test]
fn find() {
    if onnx_runtime_lib::initialize(None).is_err() { println!("skip find: ONNX Runtime unavailable"); return; }
    for (threshold, top_k, expected) in [(None, None, vec![("birthday", Some("day"), 0.8807970780), ("age", None, 0.7310585786)]),
        (Some(0.8), Some(1), vec![("birthday", Some("day"), 0.8807970780)])] {
        let dir = tempfile::tempdir().unwrap();
        let mut f = OnnxSelectorFolder::default();
        if let Some(v) = threshold { f.manifest["threshold"] = json!(v); }
        if let Some(v) = top_k { f.manifest["top_k"] = json!(v); }
        let digest = f.write(dir.path());
        let selector = OnnxArcticSelector::load(dir.path(), &digest).unwrap();
        let actual = selector.find("hello world").unwrap();
        assert_eq!(actual.len(), expected.len());
        for (finding, (template, variant, confidence)) in actual.iter().zip(expected) {
            assert_eq!(finding.template, template); assert_eq!(finding.variant.as_deref(), variant);
            assert!((finding.confidence - confidence).abs() < 0.001);
        }
        assert_eq!(selector.find(&vec!["hello"; 511].join(" ")), Err(FactExtractionError::InvalidRequest("selector source exceeds 512 tokens".into())));
        assert_eq!(selector.find(&(vec!["[SEP]"; 170].join(" ") + " hello")), Err(FactExtractionError::InvalidRequest("selector source exceeds 512 tokens".into())));
    }
}

#[test]
fn findings() {
    if onnx_runtime_lib::initialize(None).is_err() { println!("skip findings: ONNX Runtime unavailable"); return; }
    let categories: BTreeMap<String, f64> = [("age".to_string(), 0.9), ("birthday".to_string(), 0.85)].into();
    let variants: BTreeMap<String, BTreeMap<String, f64>> =
        [("birthday".to_string(), [("day".to_string(), 0.9), ("month".to_string(), 0.6)].into())].into();
    let rows = [
        ("no policy", None, vec![("age", None, 0.9), ("birthday", Some("day"), 0.85), ("birthday", Some("month"), 0.85)]),
        ("threshold 0.8 top_k 1", Some((0.8, 1)), vec![("age", None, 0.9)]),
    ];
    for (case, policy, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        let mut f = OnnxSelectorFolder::default();
        if let Some((threshold, top_k)) = policy {
            f.manifest["threshold"] = json!(threshold);
            f.manifest["top_k"] = json!(top_k);
        }
        let digest = f.write(dir.path());
        let selector = OnnxArcticSelector::load(dir.path(), &digest).unwrap();
        let expected: Vec<FactTemplateFinding> = expected.into_iter()
            .map(|(template, variant, confidence)| FactTemplateFinding { template: template.into(), variant: variant.map(Into::into), confidence })
            .collect();
        assert_eq!(selector.findings(&categories, &variants), Ok(expected), "{case}");
    }
}

#[test]
fn find_reports_failures_by_kind() {
    if onnx_runtime_lib::initialize(None).is_err() { println!("skip find_reports_failures_by_kind: ONNX Runtime unavailable"); return; }
    let mut failures = Vec::new();
    for case in ["malformed logits", "reload refused", "reload works"] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let mut f = OnnxSelectorFolder::default();
            if case == "malformed logits" { f.constants[0] = f32::NAN; }
            let digest = f.write(dir.path());
            let selector = OnnxArcticSelector::load(dir.path(), &digest).unwrap();
            if case != "malformed logits" { selector.unload(); }
            if case == "reload refused" { std::fs::remove_file(dir.path().join("model.onnx")).unwrap(); }
            let actual = selector.find("hello world");
            match case {
                "malformed logits" => assert_eq!(actual, Err(FactExtractionError::MalformedResponse("arctic selector: malformedOutput".into())), "{case}"),
                "reload refused" => assert_eq!(actual, Err(FactExtractionError::Unavailable("arctic selector: assetMismatch".into())), "{case}"),
                _ => {
                    let actual = actual.unwrap();
                    let expected = [("birthday", Some("day"), 0.8807970780), ("age", None, 0.7310585786)];
                    assert_eq!(actual.len(), expected.len(), "{case}");
                    for (finding, (template, variant, confidence)) in actual.iter().zip(expected) {
                        assert_eq!(finding.template, template, "{case}");
                        assert_eq!(finding.variant.as_deref(), variant, "{case}");
                        assert!((finding.confidence - confidence).abs() < 0.001, "{case}: {}", finding.confidence);
                    }
                }
            }
        });
        if result.is_err() { failures.push(case); } else { println!("passed row: {case}"); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
