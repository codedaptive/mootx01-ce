//! Native ONNX Runtime token classification, two package forms
//! (RUST_ONNX_ENCODER_SPEC Part 4):
//!
//! - `dynamic-int8-w8a8`: int64 ids and mask, `logits` [1, 512, 2]; W8/A8
//!   matrix multiplication, deliberately not advertised as Apple's W8/A16
//!   recipe. Installed packages keep this form.
//! - `fp16`: the Neural Engine export (the model lab's onnx-form export
//!   `token-classifier-hilo`): float16 `input_high`, `input_mid` and
//!   `input_low` [1, 512], the base-64 digits of each id
//!   (`model_runtime_kit::TokenIdSplit::Base64`, since the engine refuses
//!   int32 inputs), a float16 `attention_mask` [1, 512], and one
//!   `keep_logit` [1, 512] fp16 output, the keep logit minus the drop logit;
//!   keep probability = 1 / (1 + exp(-keep_logit)) in f64. On macOS it loads
//!   on the compute ladder:
//!   Core ML with the Neural Engine, then Core ML with the GPU, then the CPU
//!   provider, each rung a fresh session, the placement recorded
//!   (`LLMLinguaPlacement`) and logged once. A refused engine plan (Core ML
//!   builds it elsewhere without an error) is caught by the caller's engine
//!   check (`with_engine_check`) and moves the load to the GPU rung.
//!
//! ONNX Runtime is initialized once per process by `onnx_runtime_lib`; the
//! factory's library path (or `ORT_DYLIB_PATH`) is handed to it.
use model_runtime_kit::{now_millis, ClassificationRequest, ModelPackageDescriptor,
    ModelRuntimeBackend, ModelRuntimeBackendFactory, RuntimeClassification, RuntimeFailure,
    RuntimeGeneration, RuntimeMemorySample, StructuredGenerationRequest, TokenIdSplit};
use ort::{session::Session, tensor::TensorElementType, value::{Tensor, ValueType}};
use serde::Deserialize;
use std::{path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::Instant};

const PRECISION_INT8: &str = "dynamic-int8-w8a8";
const PRECISION_FP16: &str = "fp16";
const WINDOW: usize = 512;
/// The fp16 form's inputs: the `TokenIdSplit::Base64` digit planes, most
/// significant first, then the mask.
const FP16_INPUTS: [&str; 4] = ["input_high", "input_mid", "input_low", "attention_mask"];

mod display_for_llmlingua_placement;
mod engine_check;
mod form;
mod form_impl;
mod llmlingua_host_registration;
mod keep_probabilities;
mod load_llmlingua_onnx_backend;
mod llmlingua_onnx_backend;
mod llmlingua_onnx_backend_factory;
mod llmlingua_onnx_backend_factory_impl;
mod llmlingua_onnx_backend_factory_load_placed_impl;
mod llmlingua_placement;
mod model_runtime_backend_factory_for_llmlingua_onnx_backend_factory;
mod model_runtime_backend_for_llmlingua_onnx_backend;
mod placed_cache;
#[cfg(test)]
mod placed_cache_tests;
mod placed_rung;
#[cfg(test)]
mod placed_rung_tests;
mod preferred_unit;
mod prepare;
mod probabilities;
mod score_input;
#[cfg(test)]
mod tests;

pub use engine_check::EngineCheck;
pub use llmlingua_host_registration::llmlingua_host_registration;
pub use llmlingua_onnx_backend_factory::LLMLinguaOnnxBackendFactory;
pub use llmlingua_placement::LLMLinguaPlacement;
pub use load_llmlingua_onnx_backend::load_llmlingua_onnx_backend;
use form::Form;
use keep_probabilities::keep_probabilities;
use llmlingua_onnx_backend::LLMLinguaOnnxBackend;
use placed_cache::placed_cache;
use placed_rung::placed_rung;
use preferred_unit::preferred_unit;
use prepare::prepare;
use probabilities::probabilities;
use score_input::ScoreInput;
