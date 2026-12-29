use std::sync::mpsc;
use std::time::Duration;

use corpus_kit::encoder::EncoderError;

use crate::call_op::CallOp;
use crate::onnx_call_bounds::OnnxCallBounds;

use super::outcome::Outcome;
use super::panicked::panicked;
use super::spawn::spawn;

/// Runs `op` on a new helper thread and waits for the first of its answer and
/// `bound`. `Err` only when the thread cannot be spawned.
pub(super) fn call<T: Send + 'static>(name: &str, step: &str, bound: Duration, bounds: &OnnxCallBounds,
                           op: impl CallOp<T>) -> Result<Outcome<T>, EncoderError> {
    let (sender, receiver) = mpsc::channel();
    let answer = sender.clone();
    spawn(name, step, move || { let _ = answer.send(Outcome::Answered(op())); })?;
    Ok(bounds.first(bound, sender, receiver, Outcome::Overran)
        .unwrap_or_else(|| Outcome::Answered(Err(panicked(name, step)))))
}
