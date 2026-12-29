use super::onnx_tiny_engine::OnnxTinyEngine;
use fact_extraction_kit::{FactComputeUnit, FactExtractionError, FactExtractorKind, FactExtractorModelSpec};
use model_runtime_kit::{runtime_failure_for_walk, ModelPlacements};
use std::path::Path;

pub(super) fn onnx_tiny_cpu_engine(package: &Path, prefill_tokens: usize) -> Result<OnnxTinyEngine, FactExtractionError> {
    let spec = FactExtractorModelSpec {
        provider_id: "onnx-tiny-test-support".into(),
        model_id: "numind/NuExtract-1.5-tiny".into(),
        model_version: "test-support".into(),
        schema_version: "kgfact-extraction-v1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 1,
        maximum_facts_per_source: 1,
    };
    OnnxTinyEngine::load(package, &package.join("tokenizer.json"), 1, prefill_tokens, spec, FactComputeUnit::Cpu,
        &ModelPlacements::default())
        .map_err(|failure| FactExtractionError::Unavailable(runtime_failure_for_walk(failure, |e| e).to_string()))
}
