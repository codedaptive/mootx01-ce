use std::sync::mpsc;

use corpus_kit::encoder::EncoderError;

use crate::call_op::CallOp;

use super::panicked::panicked;
use super::spawn::spawn;

pub(super) fn call_untimed<T: Send + 'static>(name: &str, step: &str, op: impl CallOp<T>) -> Result<T, EncoderError> {
    let (answer, receiver) = mpsc::channel();
    spawn(name, step, move || { let _ = answer.send(op()); })?;
    receiver.recv().unwrap_or_else(|_| Err(panicked(name, step)))
}
