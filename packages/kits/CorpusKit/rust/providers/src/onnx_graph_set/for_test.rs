use corpus_kit::encoder::{ComputePlacement, PlacementUnit};
use model_runtime_kit::process_policy::EngineRefusalRule;

use crate::onnx_call_gate::OnnxCallGate;

use super::test_graph_set::graph_set;
use super::OnnxGraphSet;

impl OnnxGraphSet {
    pub fn for_test() -> Self {
        graph_set(EngineRefusalRule::FallBack, || false, || {}, ComputePlacement::on(PlacementUnit::Cpu, "onnx"))
    }

    pub fn gate_for_test(&self) -> &OnnxCallGate {
        &self.gate
    }
}
