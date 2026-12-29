use corpus_kit::encoder::EncoderError;

pub(super) fn panicked(name: &str, step: &str) -> EncoderError {
    EncoderError::InferenceFailed(format!("{name}: {step} panicked"))
}
