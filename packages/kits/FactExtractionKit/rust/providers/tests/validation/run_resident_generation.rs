use crate::resident_run_receipts::ResidentRunReceipts;
use fact_extraction_kit::TemplateAdapterTable;
use fact_extraction_kit_providers::{LoraTemplateAdapterLoader, NuExtractWorkerConfig, OnnxResidentStepRunner, ResidentTinyEngine};
use model_runtime_kit::{read_lora_base_manifest, LoraAdapterCache, ModelComputeUnit, ModelPackageDescriptor,
    ModelRuntimeBackend, ModelRuntimeBackendFactory, ModelRuntimeManager, ResidentAdapterChoice, RuntimeFailure, RuntimeHostPolicy};
use model_runtime_kit::validation_support::{peak_bytes, PeakMethod};
use model_runtime_kit_providers::{OnnxResidentBase, ResidentBase};
use std::path::PathBuf;
use std::sync::Arc;
use tokenizers::Tokenizer;

struct NoFactory;
impl ModelRuntimeBackendFactory for NoFactory {
    fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(RuntimeFailure::UnavailableBackend)
    }
}

fn setting(name: &str) -> String {
    std::env::var(name).ok().filter(|value| !value.is_empty()).expect(name)
}

pub fn run_resident_generation(choice: ResidentAdapterChoice) {
    let Some(dir) = std::env::var_os("MOOT_LORA_ONNX_BASE_DIR").filter(|value| !value.is_empty()) else {
        eprintln!("skipped resident generation: MOOT_LORA_ONNX_BASE_DIR is not set");
        return;
    };
    let dir = PathBuf::from(dir);
    let (table, template, adapter_id, adapter_dir) = match choice {
        ResidentAdapterChoice::Zero => (TemplateAdapterTable::new(vec![]).unwrap(), None, "zero".into(), None),
        ResidentAdapterChoice::Named => {
            let template = setting("MOOT_LORA_TEMPLATE");
            let table = TemplateAdapterTable::from_json(&std::fs::read(setting("MOOT_LORA_TABLE")).unwrap()).unwrap();
            let row = table.row(&template).unwrap();
            let id = row.adapter_id.clone().unwrap_or_else(|| "zero".into());
            let adapter_dir = row.adapter_id.as_ref().map(|_| PathBuf::from(setting("MOOT_LORA_ADAPTER_DIR")));
            (table, Some(template), id, adapter_dir)
        }
    };
    let locate_id = adapter_id.clone();
    let manager = Arc::new(ModelRuntimeManager::new(i64::MAX, RuntimeHostPolicy::Inline, Arc::new(NoFactory), 3_600_000));
    let cache = Arc::new(LoraAdapterCache::new(read_lora_base_manifest(&dir).unwrap(), manager,
        Box::new(move |id| adapter_dir.as_ref().filter(|_| id == locate_id).cloned())));
    let token_input = std::env::var("MOOT_LORA_ONNX_TOKEN_INPUT").ok().filter(|value| !value.is_empty())
        .unwrap_or_else(|| "input_ids".into());
    let base = Arc::new(OnnxResidentBase::load(&dir, &setting("MOOT_LORA_ONNX_PREFILL"), &setting("MOOT_LORA_ONNX_DECODE"),
        None, &token_input, Arc::clone(&cache), ModelComputeUnit::Cpu).unwrap());
    let config = NuExtractWorkerConfig::tiny_v1_5(&dir, setting("MOOT_LORA_TOKENIZER"), "1.5",
        base.load_record().prefill_input_length);
    let tokenizer = Tokenizer::from_file(&config.tokenizer_path).unwrap();
    let loader = LoraTemplateAdapterLoader::new(cache);
    let mut engine = ResidentTinyEngine::new(OnnxResidentStepRunner::new(Arc::clone(&base)), tokenizer,
        config.maximum_new_tokens, table, Box::new(loader));
    let prompt = setting("MOOT_LORA_PROMPT");
    let text = match template {
        Some(template) => engine.generate(&prompt, &template, None, None),
        None => engine.generate_zero(&prompt, None, None),
    }.unwrap();
    if let Some(refusal) = crate::resident_output_object_refusal::resident_output_object_refusal(&text) {
        panic!("{refusal}");
    }
    let record = base.load_record();
    assert_eq!(record.assets.iter().map(|asset| asset.step.as_str()).collect::<Vec<_>>(), ["prefill", "decode"]);
    assert!(record.assets.iter().all(|asset| !asset.files.is_empty()));
    let method = PeakMethod::platform_default();
    ResidentRunReceipts::write(record, base.base_manifest(), &adapter_id, "rust", peak_bytes(method).unwrap(),
        method, std::env::var_os("MOOT_LORA_RECEIPT_PATH").as_deref(), &std::env::temp_dir(), &dir).unwrap();
}
