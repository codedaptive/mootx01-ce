use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use model_runtime_kit::{
    process_policy, runtime_failure_for_walk, ModelComputeUnit, ModelPlacements, RungFailure, RuntimeFailure,
};
use model_runtime_kit_providers::onnx_compiled_entry_from_default;
use onnx_runtime_lib::{default_cache_dir, open_rung_session, OnnxRuntimeError};
use ort::session::Session;
use ort::tensor::TensorElementType;
use ort::value::ValueType;

use crate::check_onnx_lattice_graph::check_onnx_lattice_graph;
use crate::lattice_classifier_shape::LatticeClassifierShape;
use crate::lattice_load_line::lattice_load_line;
use crate::lattice_rung_error::LatticeRungError;
use crate::lattice_window_scorer::LatticeWindowScorer;
use crate::load_on_lattice_ladder::load_on_lattice_ladder;
use crate::open_lattice_rung::open_lattice_rung;
use crate::onnx_lattice_scorer::OnnxLatticeScorer;

pub fn load_onnx_lattice_scorer(
    model: &Path,
    record: &ModelPlacements,
) -> Result<Box<dyn LatticeWindowScorer>, RuntimeFailure> {
    let shape = LatticeClassifierShape::FGZ_CLASSIFIER;
    let cache_dir = default_cache_dir();
    let loaded = load_on_lattice_ladder(
        record,
        process_policy::engine_refusal_rule(),
        process_policy::engine_refused_in_process,
        process_policy::note_engine_refusal,
        |unit| onnx_compiled_entry_from_default(unit, &cache_dir, model),
        |unit| open_session(unit, model, &cache_dir, shape),
    );
    eprintln!("{}", lattice_load_line(loaded.as_ref().map(|(_, placement)| placement), ModelComputeUnit::NeuralEngine));
    let (session, _) = loaded.map_err(|failure| runtime_failure_for_walk(failure, |error| error.failure))?;
    Ok(Box::new(OnnxLatticeScorer { session, shape }))
}

fn open_session(
    unit: ModelComputeUnit,
    model: &Path,
    cache_dir: &Result<PathBuf, OnnxRuntimeError>,
    shape: LatticeClassifierShape,
) -> Result<Session, RungFailure<LatticeRungError>> {
    let session = open_lattice_rung(unit, model, cache_dir, |unit, cache_dir| {
        open_rung_session(unit, model, cache_dir, &BTreeMap::new(), Ok).map(|opened| opened.session)
    })?;
    let inputs: Vec<_> = session.inputs.iter().map(|input| signature(&input.name, &input.input_type)).collect();
    let outputs: Vec<_> = session.outputs.iter().map(|output| signature(&output.name, &output.output_type)).collect();
    check_onnx_lattice_graph(&inputs, &outputs, shape)
        .map_err(|failure| RungFailure::Failed(LatticeRungError { text: failure.to_string(), failure }))?;
    Ok(session)
}

fn signature(name: &str, value: &ValueType) -> (String, Option<TensorElementType>, Vec<i64>) {
    match value {
        ValueType::Tensor { ty, shape, .. } => (name.into(), Some(*ty), shape.to_vec()),
        _ => (name.into(), None, Vec::new()),
    }
}
