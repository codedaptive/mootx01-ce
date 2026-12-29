use std::path::PathBuf;
use std::sync::Arc;
use model_runtime_kit::{read_lora_base_manifest, LoraAdapterCache, ModelComputeUnit, ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeBackendFactory, ModelRuntimeManager, RuntimeFailure, RuntimeHostPolicy};
use model_runtime_kit::validation_support::{peak_bytes, resident_base_load_receipt, write_validation_receipt, PeakMethod};
use model_runtime_kit_providers::{OnnxResidentBase, ResidentBase};
use serde_json::Value;

struct NoFactory;

impl ModelRuntimeBackendFactory for NoFactory {
    fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(RuntimeFailure::UnavailableBackend)
    }
}

fn setting(name: &str) -> String {
    std::env::var(name).ok().filter(|value| !value.is_empty()).expect(name)
}

#[test]
#[ignore = "requires ORT_DYLIB_PATH, MOOT_LORA_ONNX_BASE_DIR, MOOT_LORA_ONNX_PREFILL, MOOT_LORA_ONNX_DECODE; optional MOOT_LORA_ONNX_EXTEND, MOOT_LORA_ONNX_TOKEN_INPUT"]
fn load_installed_base() {
    let dir = PathBuf::from(setting("MOOT_LORA_ONNX_BASE_DIR"));
    let prefill = setting("MOOT_LORA_ONNX_PREFILL");
    let decode = setting("MOOT_LORA_ONNX_DECODE");
    let extend = std::env::var("MOOT_LORA_ONNX_EXTEND").ok().filter(|name| !name.is_empty());
    let token_input = std::env::var("MOOT_LORA_ONNX_TOKEN_INPUT").ok().filter(|name| !name.is_empty())
        .unwrap_or_else(|| "input_ids".into());
    let manager = Arc::new(ModelRuntimeManager::new(i64::MAX, RuntimeHostPolicy::Inline, Arc::new(NoFactory), 3_600_000));
    let cache = Arc::new(LoraAdapterCache::new(read_lora_base_manifest(&dir).unwrap(), manager, Box::new(|_: &str| None)));
    let base = OnnxResidentBase::load(&dir, &prefill, &decode, extend.as_deref(), &token_input, cache, ModelComputeUnit::Cpu).unwrap();
    let peak = peak_bytes(PeakMethod::RuMaxrss).unwrap();

    let record = base.load_record();
    let manifest: Value = serde_json::from_slice(&std::fs::read(dir.join("base-manifest.json")).unwrap()).unwrap();
    let inputs = manifest["adapter_inputs"].as_array().unwrap();
    assert!(inputs.iter().all(|input| input["dtype"] == "float16"), "expected only float16 adapter inputs");
    assert_eq!(record.kv_max, 2048);
    assert_eq!(record.prefill_input_length, 1024);
    assert_eq!(record.advertised_maximum_input, 2048);
    assert_eq!(record.bound_adapter_input_count, inputs.len());
    assert_eq!(record.bound_adapter, "zero");
    assert_eq!(record.assets.len(), 2 + usize::from(extend.is_some()));
    for asset in &record.assets {
        assert!(asset.function.is_none());
        assert!(!asset.files.is_empty(), "model-package.json is absent or does not list {}", asset.path);
    }
    let receipt = resident_base_load_receipt(
        "rust", record, inputs.len(), &base.base_manifest().checkpoint_sha256, peak, PeakMethod::RuMaxrss,
    ).unwrap();
    write_validation_receipt(&receipt, "moot-resident-base-load-rust.json", &dir).unwrap();
}
