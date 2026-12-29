use corpus_kit::encoder::EncoderError;

/// Whether `error` is a bound's overrun or a dead model: never transient and
/// never a refusal, whatever its text says.
pub fn is_dead_or_overrun(error: &EncoderError) -> bool {
    matches!(error, EncoderError::DeadlineExceeded(_) | EncoderError::ModelDead(_))
}

pub fn passes_through(error: &EncoderError) -> bool {
    is_dead_or_overrun(error)
}

#[cfg(test)]
#[path = "dead_or_overrun_tests.rs"]
mod tests;
