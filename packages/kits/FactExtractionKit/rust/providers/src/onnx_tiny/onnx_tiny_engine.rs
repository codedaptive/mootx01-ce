use super::check_onnx_tiny_geometry::check_onnx_tiny_geometry;
use super::describe_onnx_graph::describe_onnx_graph;
use super::onnx_tiny_geometry::OnnxTinyGeometry;
use crate::model_compute_unit::model_compute_unit;
use crate::onnx_graph::{onnx_ladder_session_pair, onnx_runtime_started};
use fact_extraction_kit::{FactComputeUnit, FactExtractorModelSpec};
use half::f16;
use model_runtime_kit::{ModelPlacements, RungFailure, RuntimeFailure, WalkFailure};
use ort::session::Session;
use ort::value::{DynValue, Tensor};
use std::path::Path;
use tokenizers::Tokenizer;

use super::tiny_stop_tokens::tiny_stop_tokens;

pub(crate) struct OnnxTinyEngine {
    pub(super) prefill: Session,
    pub(super) decode: Session,
    pub(super) geometry: OnnxTinyGeometry,
    pub(super) tokenizer: Tokenizer,
    pub(super) stop_tokens: Vec<u32>,
    pub(super) maximum_new_tokens: usize,
    pub(super) spec: FactExtractorModelSpec,
    pub(super) cache: [DynValue; 2],
    pub(super) cached: Vec<u32>,
}

impl OnnxTinyEngine {
    pub(crate) fn load(
        package: &Path,
        tokenizer: &Path,
        maximum_new_tokens: usize,
        prefill_tokens: usize,
        spec: FactExtractorModelSpec,
        preferred_unit: FactComputeUnit,
        placements: &ModelPlacements,
    ) -> Result<Self, WalkFailure<RuntimeFailure>> {
        let graphs = [package.join("prefill_b.onnx"), package.join("decode_b.onnx")];
        if !graphs.iter().all(|graph| graph.is_file()) || !tokenizer.is_file() {
            return Err(WalkFailure::Failed(RuntimeFailure::AssetMismatch));
        }
        let tokenizer = load_tokenizer(tokenizer).map_err(WalkFailure::Failed)?;
        onnx_runtime_started(onnx_runtime_lib::initialize(None))?;
        let (prefill, decode, geometry) = onnx_ladder_session_pair("tiny", model_compute_unit(preferred_unit),
            placements, [&graphs[0], &graphs[1]], |prefill, decode| {
                let geometry = check_onnx_tiny_geometry(&describe_onnx_graph(prefill), &describe_onnx_graph(decode))
                    .map_err(RungFailure::Asset)?;
                let fits = geometry.prefill_tokens == prefill_tokens
                    && maximum_new_tokens.checked_add(1).is_some_and(|reserve| geometry.maximum_tokens > reserve);
                fits.then_some(geometry).ok_or(RungFailure::Asset(RuntimeFailure::AssetMismatch))
            })?;
        let stop_tokens = tiny_stop_tokens(&tokenizer);
        let cache = [zero_cache(geometry).map_err(WalkFailure::Failed)?, zero_cache(geometry).map_err(WalkFailure::Failed)?];
        Ok(Self { prefill, decode, geometry, tokenizer, stop_tokens, maximum_new_tokens, spec, cache, cached: Vec::new() })
    }
}

fn load_tokenizer(path: &Path) -> Result<Tokenizer, RuntimeFailure> {
    let mut tokenizer = Tokenizer::from_file(path).map_err(|_| RuntimeFailure::AssetMismatch)?;
    tokenizer.with_truncation(None).map_err(|_| RuntimeFailure::AssetMismatch)?;
    Ok(tokenizer)
}

fn zero_cache(geometry: OnnxTinyGeometry) -> Result<DynValue, RuntimeFailure> {
    let shape = geometry.cache_shape();
    let count = shape.iter().try_fold(1usize, |count, &size| count.checked_mul(size)).ok_or(RuntimeFailure::AssetMismatch)?;
    Tensor::from_array((shape, vec![f16::ZERO; count]))
        .map(Tensor::into_dyn)
        .map_err(|_| RuntimeFailure::AssetMismatch)
}
