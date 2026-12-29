//! The Neural Engine rule's wiring in `OnnxGraphSet` on the real Arctic
//! graphs under a scripted log (`engine_refusal::with_log_reader`), with the
//! re-attempt stamp set through `set_last_reattempt_for_test` on the
//! re-attempt clock (`deadline_test_seams::now`).
#![cfg(target_os = "macos")]

use std::path::PathBuf;

use corpus_kit::encoder::{EncoderError, PlacementUnit};
use model_runtime_kit::process_policy::EngineRefusalRule;
use model_runtime_kit::ModelCompiledEntry;
use corpus_kit_providers::deadline_test_seams;
use corpus_kit_providers::engine_refusal::{with_log_reader, LogReader};
use corpus_kit_providers::onnx_graph_set::OnnxGraphSet;
use corpus_kit_providers::onnx_span_inference::pad_chunk;
use corpus_kit_providers::{warm_engine_entry_for_test, InferenceShape};

use crate::onnx_assets_root::onnx_assets_root;
use crate::scratch::ScratchDir;

/// The Arctic graphs, when `MOOT_ONNX_ENCODER_ASSETS` and `ORT_DYLIB_PATH` name them (as
/// `onnx_encoder_tests` reads them); none otherwise, and the test says it did not run.
fn arctic(test: &str) -> Option<PathBuf> {
    let dir = onnx_assets_root("onnx_graph_set_engine_rule", test)?.join("arctic-embed-s-w60/ArcticEmbedS");
    if !dir.is_dir() {
        eprintln!("onnx_graph_set_engine_rule: {} is not a directory; {test} did not run", dir.display());
        return None;
    }
    Some(dir)
}

/// The wiring under a scripted log: a Core ML engine session whose plan the
/// log says was refused is never used (the set opens on the fallback, the
/// refusal its reason); a run under a clean log re-attempts the engine and
/// puts the set back on it; a later shape's refused plan moves the set to
/// the fallback and the run still answers.
#[test]
fn a_refused_engine_session_is_never_used_and_the_engine_is_reattempted() {
    let Some(dir) = arctic("the wiring test") else { return; };
    let cache = ScratchDir::new("engine-rule-cache");
    assert_eq!(warm_engine_entry_for_test(&dir, "ArcticEmbedS", cache.path()), Ok(ModelCompiledEntry::InPlace));
    let refused: Box<LogReader> =
        Box::new(|_| Ok(vec!["[com.apple.coreml:coreml] Hardware fall back after plan build failure.".into()]));
    let set = with_log_reader(refused, || OnnxGraphSet::open(&dir, "ArcticEmbedS", "arctic-embed-s-w60", &Ok(cache.path().to_path_buf()), PlacementUnit::NeuralEngine))
        .expect("the set opens on a fallback");
    let placement = set.placement();
    assert_ne!(placement.unit, PlacementUnit::NeuralEngine, "{placement}");
    assert!(placement.fallback_reason.as_deref().unwrap_or("").contains("Neural Engine refused"), "{placement}");
    let run = |shape: InferenceShape| {
        let tokens = vec![101_u32, 2023, 102];
        let (ids, mask) = pad_chunk(&[&tokens], shape, 0);
        let ids = ort::value::Tensor::from_array(([shape.rows, shape.length], ids)).unwrap();
        let mask = ort::value::Tensor::from_array(([shape.rows, shape.length], mask)).unwrap();
        set.run(shape, ort::inputs!["input_ids" => ids, "attention_mask" => mask], |_| Ok(()))
    };
    let shapes = set.ladder().shapes().to_vec();
    // Not due before the interval: a run stays on the fallback.
    with_log_reader(Box::new(|_| Ok(vec![])), || {
        set.set_last_reattempt_for_test(Some(deadline_test_seams::now()));
        run(shapes[0]).expect("the fallback runs");
        assert_ne!(set.placement().unit, PlacementUnit::NeuralEngine);
        // Due: the run re-attempts the engine and is back on it.
        assert_eq!(warm_engine_entry_for_test(&dir, "ArcticEmbedS", cache.path()), Ok(ModelCompiledEntry::InPlace));
        set.set_last_reattempt_for_test(None);
        run(shapes[0]).expect("the engine runs");
        assert_eq!(set.placement().unit, PlacementUnit::NeuralEngine, "{}", set.placement());
    });
    // A later shape's plan refused on the engine: the set falls back and the run answers.
    let refused_again: Box<LogReader> =
        Box::new(|_| Ok(vec!["Hardware fall back after plan build failure.".into()]));
    with_log_reader(refused_again, || {
        run(shapes[1]).expect("the refused shape runs on the fallback");
        let placement = set.placement();
        assert_ne!(placement.unit, PlacementUnit::NeuralEngine, "{placement}");
        assert!(placement.fallback_reason.as_deref().unwrap_or("").contains("Neural Engine refused"), "{placement}");
    });
}

#[test]
fn under_the_wait_rule_a_refused_engine_plan_fails_the_open() {
    let Some(dir) = arctic("the wait-rule test") else { return; };
    let cache = ScratchDir::new("engine-wait-cache");
    assert_eq!(warm_engine_entry_for_test(&dir, "ArcticEmbedS", cache.path()), Ok(ModelCompiledEntry::InPlace));
    let refused: Box<LogReader> = Box::new(|_| Ok(vec!["Hardware fall back after plan build failure.".into()]));
    let opened = with_log_reader(refused, || OnnxGraphSet::open_under_rule_for_test(&dir, "ArcticEmbedS",
        "arctic-embed-s-w60", &Ok(cache.path().to_path_buf()), PlacementUnit::NeuralEngine, EngineRefusalRule::Wait, || false, || {}));
    assert!(matches!(opened, Err(EncoderError::EngineRefused(ref reason)) if reason.contains("Neural Engine refused")));
}

#[test]
fn on_a_cold_cache_the_engine_is_not_compiled_at_use() {
    let Some(dir) = arctic("the cold-cache test") else { return; };
    let cache = ScratchDir::new("engine-cold-cache");
    let set = with_log_reader(Box::new(|_| Ok(vec![])), || OnnxGraphSet::open(&dir, "ArcticEmbedS", "arctic-embed-s-w60",
        &Ok(cache.path().to_path_buf()), PlacementUnit::NeuralEngine)).expect("the set opens below the engine");
    let placement = set.placement();
    assert_ne!(placement.unit, PlacementUnit::NeuralEngine, "{placement}");
    assert!(placement.fallback_reason.as_deref().unwrap_or("")
        .contains("neural-engine: compiled entry missing; not compiled at use"), "{placement}");
}
