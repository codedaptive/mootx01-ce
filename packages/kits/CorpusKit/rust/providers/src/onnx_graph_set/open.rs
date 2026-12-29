//! `OnnxGraphSet::open` and `OnnxGraphSet::open_with`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit};
use model_runtime_kit::process_policy::{self, EngineRefusalRule};
use onnx_runtime_lib::OnnxRuntimeError;

use crate::fall_back_watch::FallBackWatch;
use crate::onnx_call_bounds::OnnxCallBounds;
use crate::onnx_call_gate::OnnxCallGate;
use crate::onnx_session_maker::OnnxSessionMaker;
use crate::shape_ladder::ShapeLadder;

use super::{GraphState, OnnxGraphSet};

impl OnnxGraphSet {
    pub fn open(directory: &Path, artifact: &str, model_id: &str, cache_dir: &Result<PathBuf, OnnxRuntimeError>,
                unit: PlacementUnit)
        -> Result<Self, EncoderError> {
        Self::open_with(directory, artifact, model_id, cache_dir, unit, process_policy::engine_refusal_rule(),
            process_policy::engine_refused_in_process, process_policy::note_engine_refusal,
            process_policy::onnx_intra_op_threads(), OnnxCallBounds::live())
    }

    /// `open` under an explicit rule, thread count and bounds (the tests'
    /// seam, so no test sets the process-wide rule other tests' sets read).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_with(directory: &Path, artifact: &str, model_id: &str,
                 cache_dir: &Result<PathBuf, OnnxRuntimeError>, unit: PlacementUnit,
                 refusal_rule: EngineRefusalRule, refused_in_process: fn() -> bool, note_refusal: fn(),
                 intra_threads: usize, bounds: OnnxCallBounds) -> Result<Self, EncoderError> {
        let entries = std::fs::read_dir(directory)
            .map_err(|e| EncoderError::ModelUnavailable(format!("{}: {e}", directory.display())))?;
        let names: Vec<String> = entries
            .filter_map(|entry| entry.ok())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        let ladder = ShapeLadder::from_graph_file_names(artifact, names.iter().map(String::as_str))
            .map_err(|_| EncoderError::ModelUnavailable(format!("{}: no {artifact}-r<rows>_l<length>.onnx graph", directory.display())))?;
        let weights = directory.join(format!("{artifact}.weights"));
        if !weights.is_file() {
            return Err(EncoderError::ModelUnavailable(format!("{}: missing", weights.display())));
        }
        onnx_runtime_lib::initialize(None).map_err(|e| EncoderError::ModelUnavailable(e.to_string()))?;
        let mut set = Self {
            maker: OnnxSessionMaker::new(directory.to_path_buf(), artifact.to_string(), intra_threads.max(1),
                cache_dir.clone()),
            ladder,
            requested: unit,
            refusal_rule,
            refused_in_process,
            note_refusal,
            gate: OnnxCallGate::new(model_id.to_string(), bounds),
            state: Mutex::new(GraphState { placement: ComputePlacement::on(PlacementUnit::Cpu, "cpu"),
                list: None, sessions: HashMap::new(), last_reattempt: None, generation: 0,
                fall_back: FallBackWatch::default() }),
            input_names: Vec::new(),
            output_shapes: Vec::new(),
        };
        let loaded = set.choose_rung(unit)?;
        set.input_names = loaded.session.inputs.iter().map(|input| input.name.clone()).collect();
        set.output_shapes = loaded.session.outputs.iter()
            .filter_map(|output| Some((output.name.clone(), output.output_type.tensor_shape()?.to_vec())))
            .collect();
        set.install(&mut set.lock(), loaded);
        Ok(set)
    }
}
