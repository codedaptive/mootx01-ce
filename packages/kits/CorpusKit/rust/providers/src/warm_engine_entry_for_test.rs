use std::collections::BTreeMap;
use std::path::Path;

use corpus_kit::encoder::EncoderError;
use model_runtime_kit::{ModelCompiledEntry, ModelComputeUnit};
use model_runtime_kit_providers::onnx_compiled_entry_from_default;
use onnx_runtime_lib::{open_rung_session, ComputeUnit};

use crate::shape_ladder::ShapeLadder;

pub fn warm_engine_entry_for_test(dir: &Path, artifact: &str, cache: &Path) -> Result<ModelCompiledEntry, EncoderError> {
    let names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| EncoderError::ModelUnavailable(format!("{}: {e}", dir.display())))?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .collect();
    let probe = ShapeLadder::from_graph_file_names(artifact, names.iter().map(String::as_str))?.smallest();
    let graph = dir.join(format!("{artifact}-{}.onnx", probe.entrypoint_name()));
    open_rung_session(ComputeUnit::NeuralEngine, &graph, Some(cache), &BTreeMap::new(), Ok)
        .map_err(|e| EncoderError::LoadFailed(e.to_string()))?;
    Ok(onnx_compiled_entry_from_default(ModelComputeUnit::NeuralEngine, &Ok(cache.to_path_buf()), &graph))
}
