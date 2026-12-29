//! `OnnxGraphSet::engine_checked`.

use std::collections::BTreeMap;
use std::path::Path;

use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit};
use onnx_runtime_lib::{provider_lists, ComputeUnit, OnnxRuntimeError, RungProviders};
use ort::session::Session;

use crate::shape_ladder::InferenceShape;

use super::OnnxGraphSet;

impl OnnxGraphSet {
    pub(super) fn engine_checked(&self, shape: InferenceShape, placement: &ComputePlacement, session: Session,
                      started: std::time::Instant) -> Result<Session, EncoderError> {
        if !cfg!(target_os = "macos") || !engine_check_applies(placement,
            || engine_list_names(self.maker.rung_cache_dir(ComputeUnit::NeuralEngine))) {
            return Ok(session);
        }
        let Some(evidence) = crate::engine_refusal::refusal_since(started) else { return Ok(session) };
        drop(session);
        let graph = self.maker.graph_path(shape);
        let cleared = match self.maker.rung_cache_dir(ComputeUnit::NeuralEngine) {
            Ok(Some(dir)) => onnx_runtime_lib::remove_cached_graph(dir, &graph),
            Ok(None) => Ok(0),
            Err(error) => Err(error),
        };
        Err(EncoderError::EngineRefused(refusal_reason(&graph, &evidence, cleared)))
    }
}

fn refusal_reason(graph: &Path, evidence: &str, cleared: Result<usize, OnnxRuntimeError>) -> String {
    let refused = format!("the Neural Engine refused {} (transient; retry later): {evidence}", graph.display());
    format!("{refused}{}", model_runtime_kit_providers::refusal_clear_ending(&cleared))
}

fn engine_list_names(cache: Result<Option<&Path>, OnnxRuntimeError>) -> Result<Vec<&'static str>, String> {
    list_names(cache.and_then(|dir| provider_lists(ComputeUnit::NeuralEngine, dir, &BTreeMap::new()))
        .map_err(|error| error.to_string()))
}

fn list_names(answer: Result<RungProviders, String>) -> Result<Vec<&'static str>, String> {
    match answer? {
        RungProviders::Lists(lists) => Ok(lists.iter().map(|list| list.name).collect()),
        RungProviders::Gap(gap) => Err(gap.to_string()),
    }
}

fn engine_check_applies(placement: &ComputePlacement,
                        engine_list_names: impl FnOnce() -> Result<Vec<&'static str>, String>) -> bool {
    placement.unit == PlacementUnit::NeuralEngine
        && engine_list_names().map_or(true, |names| names.contains(&placement.provider.as_str()))
}

#[cfg(test)]
#[path = "engine_checked_tests.rs"]
mod tests;
