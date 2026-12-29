use fact_extraction_kit::FactComputeUnit;
use model_runtime_kit::{ModelPackageDescriptor, ModelPlacements, ModelRuntimeBackend, RuntimeFailure, WalkFailure};

use super::{OnnxTinyPackage, TinyBackend};
use crate::onnx_tiny::OnnxTinyEngine;

impl OnnxTinyPackage {
    pub fn tiny_backend(descriptor: &ModelPackageDescriptor, _judge_template_sha256: Option<&str>)
        -> Result<Box<dyn ModelRuntimeBackend>, WalkFailure<RuntimeFailure>> {
        let config = Self::worker_config(descriptor).map_err(WalkFailure::Failed)?;
        let engine = OnnxTinyEngine::load(&config.onnx_asset, &config.tokenizer_path, config.maximum_new_tokens,
            config.prefill_tokens, config.spec(), FactComputeUnit::Gpu, &ModelPlacements::default())?;
        Ok(Box::new(TinyBackend(Some(engine))))
    }
}
