use corpus_kit::encoder::EncoderError;

use crate::dead_or_overrun::passes_through;

pub(super) fn creation_text<T>(result: Result<T, EncoderError>) -> Result<Result<T, String>, EncoderError> {
    match result {
        Ok(value) => Ok(Ok(value)),
        Err(error) if passes_through(&error) => Err(error),
        Err(EncoderError::LoadFailed(text)) => Ok(Err(text)),
        Err(other) => Ok(Err(other.to_string())),
    }
}
