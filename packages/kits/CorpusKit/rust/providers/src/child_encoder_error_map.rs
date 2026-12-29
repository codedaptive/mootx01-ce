use corpus_kit::encoder::EncoderError;
use model_runtime_kit::mootai_child::MootAIFailure;
use model_runtime_kit::RuntimeFailure;

pub(crate) fn child_encoder_error(model: &str, failure: MootAIFailure) -> EncoderError {
    match failure {
        MootAIFailure::Answered { code, message } => match code.as_deref() {
            Some("waiting") => EncoderError::EngineRefused(message),
            Some("modelOff" | "unavailable") => EncoderError::ModelUnavailable(format!("{model}: {message}")),
            _ => EncoderError::InferenceFailed(message),
        },
        MootAIFailure::Unavailable(message) => EncoderError::ModelUnavailable(format!("{model}: {message}")),
        failure @ MootAIFailure::PreviousChildNotExited { .. } =>
            EncoderError::ModelUnavailable(format!("{model}: {failure}")),
        MootAIFailure::Runtime(RuntimeFailure::UnavailableBackend) =>
            EncoderError::ModelUnavailable(format!("{model}: the breaker of the model's mootai child is open")),
        MootAIFailure::Runtime(failure) => EncoderError::InferenceFailed(failure.to_string()),
        MootAIFailure::InferenceFailed(message) | MootAIFailure::MalformedResponse(message)
        | MootAIFailure::TimedOut(message) => EncoderError::InferenceFailed(message),
    }
}
