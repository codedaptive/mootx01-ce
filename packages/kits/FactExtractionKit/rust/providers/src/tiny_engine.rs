use std::sync::{Arc, Mutex, MutexGuard};

use model_runtime_kit::compile_ahead::CompileAheadQueue;
use model_runtime_kit::process_policy::EngineRefusalRule;
use model_runtime_kit::{ModelHostError, ModelPlacement, ModelPlacements, RuntimeFailure, WalkFailure};

use crate::onnx_tiny::OnnxTinyEngine;
use crate::worker_command::Configuration;

mod tiny_compile;
mod tiny_load_at_use;
mod tiny_load_error;

use tiny_compile::tiny_compile;
use tiny_load_at_use::tiny_load_at_use;
use tiny_load_error::tiny_load_error;

pub(crate) struct TinyEngine {
    engine: Mutex<OnnxTinyEngine>,
    placements: ModelPlacements,
}

impl TinyEngine {
    pub(crate) fn load(arguments: &[String], rule: EngineRefusalRule, queue: Option<&CompileAheadQueue>)
        -> Result<Self, ModelHostError> {
        let config = Arc::new(crate::worker_command::parse_arguments(arguments.iter().cloned()).map_err(ModelHostError::Failed)?);
        let placements = ModelPlacements::default();
        let compiled = Arc::clone(&config);
        let engine = tiny_load_at_use(queue, rule, || onnx_tiny(&config, &placements), tiny_compile(move || {
            onnx_tiny(&compiled, &ModelPlacements::default()).map_err(|failure| tiny_load_error(failure, rule))
        }))?;
        Ok(Self { engine: Mutex::new(engine), placements })
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, OnnxTinyEngine> {
        self.engine.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(crate) fn take_placement(&self) -> Option<ModelPlacement> {
        let unsent = self.placements.take_unsent();
        for placement in &unsent { ModelPlacements::shared().record(placement.clone()); }
        unsent.into_iter().last()
    }
}

fn onnx_tiny(config: &Configuration, placements: &ModelPlacements) -> Result<OnnxTinyEngine, WalkFailure<RuntimeFailure>> {
    OnnxTinyEngine::load(&config.onnx_asset, &config.tokenizer, config.maximum_new_tokens, config.prefill_tokens,
        config.spec.clone(), config.preferred_unit, placements)
}
