use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use corpus_kit::encoder::{ComputePlacement, PlacementUnit};
use model_runtime_kit::process_policy::EngineRefusalRule;

use super::{GraphState, OnnxGraphSet};
use crate::fall_back_watch::FallBackWatch;
use crate::onnx_call_bounds::OnnxCallBounds;
use crate::onnx_call_gate::OnnxCallGate;
use crate::onnx_session_maker::OnnxSessionMaker;
use crate::shape_ladder::ShapeLadder;

pub(super) fn graph_set(rule: EngineRefusalRule, refused_in_process: fn() -> bool, note_refusal: fn(),
                        placement: ComputePlacement) -> OnnxGraphSet {
    let path = PathBuf::from("/nonexistent/corpuskit-reattempt");
    OnnxGraphSet {
        maker: OnnxSessionMaker::new(path.clone(), "Art".into(), 1, Ok(path.clone())),
        ladder: ShapeLadder::from_graph_file_names("Art", ["Art-r1_l32.onnx"]).unwrap(),
        requested: PlacementUnit::NeuralEngine,
        refusal_rule: rule,
        refused_in_process,
        note_refusal,
        gate: OnnxCallGate::new("model-r".into(), OnnxCallBounds::live()),
        state: Mutex::new(GraphState {
            placement,
            list: None,
            sessions: HashMap::new(),
            last_reattempt: None,
            generation: 0,
            fall_back: FallBackWatch::default(),
        }),
        input_names: Vec::new(),
        output_shapes: Vec::new(),
    }
}
