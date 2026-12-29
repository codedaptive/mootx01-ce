use std::sync::Mutex;

use crate::onnx_call_bounds::OnnxCallBounds;

mod call;
mod call_untimed;
mod gate_calls;
mod outcome;
mod panicked;
mod settle;
mod spawn;

pub struct OnnxCallGate {
    model: String,
    bounds: OnnxCallBounds,
    marks: Mutex<Marks>,
}

#[derive(Default)]
struct Marks {
    dead: Option<String>,
}
