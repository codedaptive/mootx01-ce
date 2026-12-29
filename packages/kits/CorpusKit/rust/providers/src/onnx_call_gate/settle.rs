use std::time::Duration;

use corpus_kit::encoder::EncoderError;

use crate::onnx_call_bounds::OnnxCallBounds;

use super::outcome::Outcome;

pub(super) fn settle<T>(name: &str, step: &str, bound: Duration, outcome: Outcome<T>,
             overran: impl FnOnce(String)) -> Result<T, EncoderError> {
    match outcome {
        Outcome::Answered(result) => result,
        Outcome::Overran => {
            let cause = format!("{step} did not return within {}", OnnxCallBounds::describe(bound));
            let error = EncoderError::DeadlineExceeded(format!("{name}: {cause}"));
            overran(cause);
            Err(error)
        }
    }
}
