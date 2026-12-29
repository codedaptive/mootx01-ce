//! One ONNX asset: the fixed-shape graphs of an artifact, their shared
//! weights, one ONNX Runtime session per shape created on first use and
//! kept, and where the sessions run (RUST_ONNX_ENCODER_SPEC Part 2, items
//! 3, 4 and 6). Both encoder seams are built on it.

use std::sync::Mutex;

use corpus_kit::encoder::PlacementUnit;

use model_runtime_kit::process_policy::EngineRefusalRule;
use crate::onnx_call_gate::OnnxCallGate;
use crate::onnx_session_maker::OnnxSessionMaker;
use crate::shape_ladder::ShapeLadder;

// The set's own pieces, each in its file beside this one; as child modules they
// read the set's private fields without widening them.
#[path = "onnx_graph_set_creation_text.rs"]
mod creation_text;
#[path = "onnx_graph_set_install.rs"]
mod install;
#[path = "onnx_graph_set_load_probe.rs"]
mod load_probe;
#[path = "onnx_graph_set_loaded.rs"]
mod loaded;
#[path = "onnx_graph_set_lock.rs"]
mod lock;
#[path = "onnx_graph_set_reattempt_lists.rs"]
mod reattempt_lists;
#[path = "onnx_graph_set_reattempt_start.rs"]
mod reattempt_start;
#[path = "onnx_graph_set_session.rs"]
mod session;
#[cfg(feature = "test-seams")]
#[path = "onnx_graph_set_test_seams.rs"]
mod test_seams;
#[cfg(feature = "test-seams")]
#[path = "onnx_graph_set_open_under_rule_for_test.rs"]
mod open_under_rule_for_test;
use creation_text::creation_text;
use loaded::Loaded;
use graph_state::GraphState;

// The set's later pieces, in `onnx_graph_set/`.
mod accessors;
mod choose_rung;
mod dead_reason;
mod engine_checked;
mod fall_back;
mod graph_state;
mod ladder_walk;
mod open;
mod read_f16_output;
mod reattempt_engine;
mod reattempt_seconds;
mod run;
mod rung_failure_of;
#[cfg(any(test, feature = "test-seams"))]
mod test_graph_set;
#[cfg(feature = "test-seams")]
mod for_test;
pub use read_f16_output::read_f16_output;
pub use reattempt_seconds::REATTEMPT_SECONDS;

/// The graphs of one artifact in one directory.
pub struct OnnxGraphSet {
    /// The graph directory, the artifact and the sessions' intra-op thread
    /// count (`process_policy::onnx_intra_op_threads` when the set opened).
    maker: OnnxSessionMaker,
    ladder: ShapeLadder,
    /// The unit the caller asked for.
    requested: PlacementUnit,
    /// The process's engine refusal rule when the set opened
    /// (`process_policy::engine_refusal_rule`).
    refusal_rule: EngineRefusalRule,
    refused_in_process: fn() -> bool,
    note_refusal: fn(),
    gate: OnnxCallGate,
    state: Mutex<GraphState>,
    input_names: Vec<String>,
    output_shapes: Vec<(String, Vec<i64>)>,
}
