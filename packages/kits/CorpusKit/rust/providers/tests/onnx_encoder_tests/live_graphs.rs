//! The ignored tests over the exported graphs and the ONNX runtime library.

use std::path::PathBuf;

use corpus_kit::encoder::{CrossEncoderProfile, PairInference, PlacementUnit, SpanInference};
use corpus_kit_providers::onnx_pair_inference::OnnxPairInference;
use corpus_kit_providers::onnx_span_inference::OnnxSpanInference;
use corpus_kit_providers::{warm_engine_entry_for_test, InferenceShape};
use model_runtime_kit::ModelCompiledEntry;

use super::support::*;

#[test]
#[ignore = "requires MOOT_ONNX_ENCODER_ASSETS and ORT_DYLIB_PATH"]
fn the_arctic_graphs_encode_on_the_engine_and_return_input_order() {
    let dir = asset_dir("arctic-embed-s-w60")
        .expect("MOOT_ONNX_ENCODER_ASSETS must contain arctic-embed-s-w60; ORT_DYLIB_PATH is required");
    if cfg!(target_os = "macos") {
        let cache = onnx_runtime_lib::default_cache_dir().expect("the default cache directory");
        assert_eq!(warm_engine_entry_for_test(&dir.join("ArcticEmbedS"), "ArcticEmbedS", &cache), Ok(ModelCompiledEntry::InPlace));
    }
    let seam = OnnxSpanInference::load(&arctic_spec(), &dir, PlacementUnit::NeuralEngine).expect("the exported Arctic graphs load");
    let shapes: Vec<String> = seam.shapes().iter().map(InferenceShape::entrypoint_name).collect();
    assert_eq!(shapes, ["r1_l32", "r1_l64", "r16_l128", "r64_l128", "r16_l256", "r1_l512"]);
    let placement = seam.compute_placement().expect("the ONNX seam reports where it runs");
    if cfg!(target_os = "macos") {
        assert_eq!(placement.unit, PlacementUnit::NeuralEngine, "{placement}");
        assert_eq!(placement.provider, "coreml");
    }
    let texts = ["the api timeout is 30 seconds", "", "paris is the capital and largest city of france", "grocery list apples and oranges"];
    let vectors = seam.pooled_batch(&texts).unwrap();
    assert_eq!(vectors.len(), 4);
    assert!(vectors[1].is_empty(), "empty text has no vector");
    for (i, v) in vectors.iter().enumerate().filter(|(i, _)| *i != 1) {
        assert_eq!(v.len(), 384, "text {i}");
        assert!(v.iter().all(|x| x.is_finite()));
    }
    // The same text alone and in a batch gives the same vector: each row is
    // computed alone and its pad is masked.
    let alone = seam.pooled_batch(&[texts[2]]).unwrap();
    let agreement = cosine(&alone[0], &vectors[2]);
    assert!(agreement > 0.9999, "alone vs batched cosine {agreement}");
    // Forty short texts cross the 16-row shape into 64×128 and still come
    // back in order; a long one rides alone on 1×512.
    let many: Vec<String> = (0..40).map(|i| format!("sentence number {i} about the api")).collect();
    let mut refs: Vec<&str> = many.iter().map(String::as_str).collect();
    let long = "word ".repeat(300);
    refs.insert(7, &long);
    let out = seam.pooled_batch(&refs).unwrap();
    assert_eq!(out.len(), 41);
    let seventh = seam.pooled_batch(&[refs[8]]).unwrap();
    assert!(cosine(&seventh[0], &out[8]) > 0.9999);
}

#[test]
#[ignore = "requires MOOT_ONNX_ENCODER_ASSETS and ORT_DYLIB_PATH"]
fn the_minilm_graphs_rank_the_fixture_pairs_and_report_the_engine() {
    let dir = asset_dir("ms-marco-minilm-l6-cross-v1")
        .expect("MOOT_ONNX_ENCODER_ASSETS must contain ms-marco-minilm-l6-cross-v1; ORT_DYLIB_PATH is required");
    if cfg!(target_os = "macos") {
        let cache = onnx_runtime_lib::default_cache_dir().expect("the default cache directory");
        assert_eq!(warm_engine_entry_for_test(&dir.join("MsMarcoMinilmL6CrossV1"), "MsMarcoMinilmL6CrossV1", &cache),
            Ok(ModelCompiledEntry::InPlace));
    }
    let seam = OnnxPairInference::load(&CrossEncoderProfile::minilm_l6(), &dir, PlacementUnit::NeuralEngine).expect("the exported MiniLM graphs load");
    assert_eq!(seam.backend(), "onnx");
    let placement = seam.compute_placement().unwrap();
    if cfg!(target_os = "macos") {
        assert_eq!(placement.unit, PlacementUnit::NeuralEngine, "{placement}");
    }
    // On macOS an engine request is honoured (above), a GPU request registers
    // Core ML with the GPU and never the engine, and a CPU request registers
    // the CPU provider alone; each is reported as requested.
    if cfg!(target_os = "macos") {
        for (unit, provider) in [(PlacementUnit::Gpu, "coreml"), (PlacementUnit::Cpu, "cpu")] {
            let placed = OnnxPairInference::load(&CrossEncoderProfile::minilm_l6(), &dir, unit).expect("the graphs load").compute_placement().unwrap();
            assert_eq!((placed.unit, placed.provider.as_str(), placed.fallback_reason.as_deref()), (unit, provider, None), "{placed}");
        }
    }
    let spans = [
        "paris is the capital and largest city of france",
        "the api timeout is 30 seconds",
        "grocery list apples and oranges and a long tail of words to make this row the longest of the three",
    ];
    let logits = seam.logits("what is the capital of france", &spans).unwrap();
    assert_eq!(logits.len(), 3);
    assert!(logits[0] > logits[1] && logits[0] > logits[2], "the matching span scores highest: {logits:?}");
    // Seventeen pairs cross from 16×128 to 64×128; the order of the first
    // three is unchanged by the company they keep.
    let mut many: Vec<&str> = spans.to_vec();
    let filler: Vec<String> = (0..14).map(|i| format!("unrelated sentence {i}")).collect();
    many.extend(filler.iter().map(String::as_str));
    let batched = seam.logits("what is the capital of france", &many).unwrap();
    assert_eq!(batched.len(), 17);
    for (a, b) in logits.iter().zip(&batched[..3]) {
        assert!((a - b).abs() < 0.05, "alone {a} vs batched {b}");
    }
}

/// The shared reference vector
/// (`SynapseKit/Tests/Fixtures/encoder/cross_encoder_reference_logits.json`):
/// conversational pairs and one that truncates at 512 tokens, each within the
/// fixture's tolerance of float32, every query's pairs in the float32 order.
#[test]
#[ignore = "requires MOOT_ONNX_ENCODER_ASSETS and ORT_DYLIB_PATH"]
fn the_minilm_graphs_reproduce_the_shared_reference_vector() {
    let dir = asset_dir("ms-marco-minilm-l6-cross-v1")
        .expect("MOOT_ONNX_ENCODER_ASSETS must contain ms-marco-minilm-l6-cross-v1; ORT_DYLIB_PATH is required");
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../SynapseKit/Tests/Fixtures/encoder/cross_encoder_reference_logits.json");
    let fixture: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("reference vector")).expect("JSON");
    let tolerance = fixture["tolerance"].as_f64().expect("tolerance") as f32;
    let seam = OnnxPairInference::load(&CrossEncoderProfile::minilm_l6(), &dir, PlacementUnit::NeuralEngine).expect("the exported MiniLM graphs load");
    let mut by_query: std::collections::BTreeMap<String, Vec<(f32, f32)>> = std::collections::BTreeMap::new();
    for pair in fixture["pairs"].as_array().expect("pairs") {
        let query = pair["query"].as_str().unwrap();
        let span = pair["span"].as_str().unwrap();
        let expected = pair["logit"].as_f64().unwrap() as f32;
        let actual = seam.logits(query, &[span]).unwrap()[0];
        assert!((actual - expected).abs() < tolerance, "{query} / {span:.40}: {actual} vs {expected}");
        by_query.entry(query.to_string()).or_default().push((expected, actual));
    }
    for (query, mut scored) in by_query {
        let mut by_actual = scored.clone();
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        by_actual.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        assert_eq!(scored, by_actual, "float32 order for {query}");
    }
}

/// The Neural Engine rule, live: with the engine held by another
/// process (`MOOT_ONNX_ENGINE_HELD=1`, set by whoever holds it), Core ML builds
/// the Arctic plan elsewhere without an error; the product reads the refusal
/// from the process log, drops that session and its compiled entry, and
/// reports the next list as a fallback with the refusal as its reason.
#[test]
#[ignore = "requires MOOT_ONNX_ENCODER_ASSETS, ORT_DYLIB_PATH and MOOT_ONNX_ENGINE_HELD=1"]
fn an_engine_refusal_is_never_used() {
    assert_eq!(
        std::env::var("MOOT_ONNX_ENGINE_HELD").expect("MOOT_ONNX_ENGINE_HELD must be set to 1"),
        "1",
        "the Neural Engine must be held by another process"
    );
    let dir = asset_dir("arctic-embed-s-w60")
        .expect("MOOT_ONNX_ENCODER_ASSETS must contain arctic-embed-s-w60; ORT_DYLIB_PATH is required");
    if cfg!(target_os = "macos") {
        let cache = onnx_runtime_lib::default_cache_dir().expect("the default cache directory");
        assert_eq!(warm_engine_entry_for_test(&dir.join("ArcticEmbedS"), "ArcticEmbedS", &cache), Ok(ModelCompiledEntry::InPlace));
    }
    let seam = OnnxSpanInference::load(&arctic_spec(), &dir, PlacementUnit::NeuralEngine).expect("the graphs load on a fallback");
    let placement = seam.compute_placement().expect("the ONNX seam reports where it runs");
    println!("ENGINE_REFUSAL placement={placement}");
    assert_ne!(placement.unit, PlacementUnit::NeuralEngine, "{placement}");
    assert!(placement.fallback_reason.as_deref().unwrap_or("").contains("Neural Engine refused"), "{placement}");
}
