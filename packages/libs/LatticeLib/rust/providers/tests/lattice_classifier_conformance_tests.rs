// codechi:test rit
use crate::support::{backend, request, strings, tokenizer, u32s, vector};
use lattice_lib_providers::{
    classification_windows, label_pool, label_window, load_prompt_tokenizer, prompt_ids, LatticeClassTokenPooling,
    LatticeClassifierShape, RESERVED_MARKERS,
};
use model_runtime_kit::{ModelRuntimeBackend, RuntimeFailure};
use serde_json::Value;
use std::{collections::BTreeMap, sync::atomic::AtomicBool};

#[test]
fn invalid_gliclass_tokenizer_is_asset_mismatch() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("tokenizer.json");
    std::fs::write(&path, "{}").unwrap();

    assert_eq!(load_prompt_tokenizer(&path).unwrap_err(), RuntimeFailure::AssetMismatch);
}

#[test]
fn prompt_ids_equal_the_hf_reference() {
    let v = vector("gliclass_prompt_ids_v1.json");
    assert_eq!(v["tokenizer"], "gliclass_tokenizer_v1.json");
    let tok = tokenizer();
    let cases = v["cases"].as_array().unwrap();
    assert!(cases.len() >= 10);
    for case in cases {
        let (ids, special) = prompt_ids(&tok, &strings(&case["labels"]), case["text"].as_str().unwrap()).unwrap();
        assert_eq!(ids, u32s(&case["ids"]), "{}", case["name"]);
        assert_eq!(special, u32s(&case["special_tokens_mask"]), "{}", case["name"]);
    }
}

#[test]
fn windows_match_the_shared_vector() {
    let v = vector("gliclass_prompt_ids_v1.json");
    let cases: BTreeMap<String, &Value> =
        v["cases"].as_array().unwrap().iter().map(|c| (c["name"].as_str().unwrap().to_owned(), c)).collect();
    for w in v["windows"]["cases"].as_array().unwrap() {
        let case = cases[w["case"].as_str().unwrap()];
        let (ids, special) = (u32s(&case["ids"]), u32s(&case["special_tokens_mask"]));
        let limit = w["limit"].as_u64().unwrap() as usize;
        let result = classification_windows(&ids, &special, limit);
        if let Some(error) = w["error"].as_str() {
            assert_eq!(error, "resourceDenied");
            assert_eq!(result.unwrap_err(), RuntimeFailure::ResourceDenied, "{}@{limit}", w["case"]);
            continue;
        }
        let windows = result.unwrap();
        let expected: Vec<Vec<u32>> = serde_json::from_value(w["windows"].clone()).unwrap();
        assert_eq!(windows, expected, "{}@{limit}", w["case"]);
        let spans: Vec<Vec<[usize; 2]>> = serde_json::from_value(w["label_spans"].clone()).unwrap();
        let label_count = case["labels"].as_array().unwrap().len();
        for (window, spans) in windows.into_iter().zip(spans) {
            let pooled = label_window(window, label_count, 50_368, 50_369).unwrap();
            assert_eq!(pooled.label_spans.iter().map(|&(a, b)| [a, b]).collect::<Vec<_>>(), spans);
        }
    }
}

#[test]
fn runtime_refuses_exactly_the_four_reserved_markers() {
    assert_eq!(RESERVED_MARKERS, ["<<LABEL>>", "<<SEP>>", "[CLS]", "[SEP]"]);
    for case in vector("gliclass_selector_v1.json")["runtime_markers"]["cases"].as_array().unwrap() {
        let labels = strings(&case["labels"]);
        let (mut runtime, _) = backend(LatticeClassifierShape::FGZ_CLASSIFIER, vec![]);
        let result = runtime.classify(&request(&labels, case["text"].as_str().unwrap()), &AtomicBool::new(false));
        if case["reject"].as_bool().unwrap() {
            assert_eq!(result.unwrap_err(), RuntimeFailure::ReservedMarker, "{}", case["text"]);
        } else {
            assert_eq!(result.unwrap().scores.len(), labels.len(), "{}", case["text"]);
        }
    }
}

#[test]
fn probability_is_sigmoid_of_max_window_logit_over_temperature() {
    let prompts = vector("gliclass_prompt_ids_v1.json");
    let selector = vector("gliclass_selector_v1.json");
    for s in selector["scoring"]["cases"].as_array().unwrap() {
        let case = prompts["cases"].as_array().unwrap().iter().find(|c| c["name"] == s["prompt_case"]).unwrap();
        let limit = s["limit"].as_u64().unwrap() as usize;
        let expected: Vec<Vec<u32>> = prompts["windows"]["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|w| w["case"] == s["prompt_case"] && w["limit"].as_u64() == Some(limit as u64))
            .map(|w| serde_json::from_value(w["windows"].clone()).unwrap())
            .unwrap_or_else(|| vec![u32s(&case["ids"])]);
        let logits: Vec<Vec<f32>> = serde_json::from_value(s["window_logits"].clone()).unwrap();
        let shape = LatticeClassifierShape {
            label_capacity: s["label_capacity"].as_u64().unwrap() as usize,
            sequence_length: limit,
            temperature: s["temperature"].as_f64().unwrap(),
            class_token_pooling: LatticeClassTokenPooling::Average,
        };
        let (mut runtime, seen) = backend(shape, logits.clone());
        let result = runtime
            .classify(&request(&strings(&case["labels"]), case["text"].as_str().unwrap()), &AtomicBool::new(false))
            .unwrap();
        let seen = seen.lock().unwrap();
        assert_eq!(seen.iter().map(|w| w.ids.clone()).collect::<Vec<_>>(), expected, "{}", s["name"]);
        assert_eq!(seen.len(), logits.len(), "{}", s["name"]);
        let probabilities: Vec<f64> = serde_json::from_value(s["probabilities"].clone()).unwrap();
        assert_eq!(result.scores.len(), probabilities.len());
        for (score, p) in result.scores.iter().zip(probabilities) {
            assert!((score.value - p).abs() < 1e-12, "{} {}: {} != {p}", s["name"], score.label_id, score.value);
        }
    }
}

#[test]
fn fgz_classifier_shape_is_kept() {
    let shape = LatticeClassifierShape::FGZ_CLASSIFIER;
    let (label, text) = (50_368, 50_369);
    let window = label_window(vec![1, label, 7, label, 8, text, 9], 2, label, text).unwrap();
    assert_eq!(window.label_spans, [(1, 3), (3, 7)]);
    assert_eq!(
        label_pool(&window, shape.class_token_pooling, window.ids.len()),
        [0.0, 0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.25, 0.25, 0.25, 0.25]
    );
    assert_eq!(
        shape,
        LatticeClassifierShape {
            label_capacity: 14,
            sequence_length: 1024,
            temperature: 1.0,
            class_token_pooling: LatticeClassTokenPooling::Average
        }
    );
    let (mut runtime, _) = backend(shape, vec![]);
    let labels: Vec<String> = (0..15).map(|i| format!("label {i}")).collect();
    assert_eq!(runtime.classify(&request(&labels, "x"), &AtomicBool::new(false)).unwrap_err(), RuntimeFailure::ResourceDenied);
    let big = "a".repeat(131_073);
    assert_eq!(
        runtime.classify(&request(&["a".into()], &big), &AtomicBool::new(false)).unwrap_err(),
        RuntimeFailure::ResourceDenied
    );
}
