// codechi:test zit
use crate::col_support::{col_small_descriptor, scores, COL_SMALL_TEXTS};
use model_runtime_kit::{ModelCompiledEntry, ModelComputeUnit};
use model_runtime_kit_providers::{coreml_entry, unit_cache_dir_from_default, LLMLinguaOnnxBackendFactory};
use onnx_runtime_lib::ComputeUnit;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
#[ignore = "requires ONNX Runtime and the COL small fp16 ONNX package: set ORT_DYLIB_PATH and MOOT_COL_SMALL_ONNX_ASSET"]
fn engine_refusal_drops_the_session_and_falls_back() {
    let model = std::env::var_os("MOOT_COL_SMALL_ONNX_ASSET").expect("MOOT_COL_SMALL_ONNX_ASSET");
    std::env::var_os("ORT_DYLIB_PATH").expect("ORT_DYLIB_PATH");
    let model = std::fs::canonicalize(model).expect("model path");
    onnx_runtime_lib::initialize(None).expect("initialize ONNX Runtime");
    let default_cache = onnx_runtime_lib::default_cache_dir();
    let cache = unit_cache_dir_from_default(ModelComputeUnit::NeuralEngine, &default_cache)
        .expect("cache directory").expect("neural-engine cache");
    drop(onnx_runtime_lib::open_rung_session(ComputeUnit::NeuralEngine, &model, Some(cache), &BTreeMap::new(), Ok)
        .expect("seed neural-engine session"));
    assert_eq!(coreml_entry(cache, &model), ModelCompiledEntry::InPlace);
    let descriptor = col_small_descriptor(&model);
    let calls = Arc::new(AtomicUsize::new(0));
    let check_calls = Arc::clone(&calls);
    let factory = LLMLinguaOnnxBackendFactory::default().with_engine_check(Arc::new(move |_, _, _| {
        check_calls.fetch_add(1, Ordering::SeqCst);
        Some("injected refusal".to_string())
    }));
    let (mut backend, placement) = factory.load_placed(&descriptor).expect("load");

    assert_eq!(placement.requested_unit, "neural-engine");
    assert_eq!(placement.unit, "cpu");
    let reason = placement.fallback_reason.as_deref().expect("fallback reason");
    assert!(reason.starts_with("neural-engine: injected refusal; the plan was discarded and "));
    assert!(reason.contains("; gpu: compiled entry missing; not compiled at use"));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(coreml_entry(cache, &model), ModelCompiledEntry::Missing);
    let (ids, _) = COL_SMALL_TEXTS[0];
    assert_eq!(scores(backend.as_mut(), ids).len(), ids.len());
    backend.unload();
}
