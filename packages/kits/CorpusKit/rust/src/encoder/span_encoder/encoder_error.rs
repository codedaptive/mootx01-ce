// encoder_error.rs: `EncoderError`, the failure classes of building or running a span encoder.

use std::fmt;

/// Failure classes of building or running a span encoder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncoderError {
    ModelUnavailable(String),
    /// `sha256(vocab.txt)` in the model directory differs from
    /// `EncoderModelSpec::tokenizer_hash`: the weights and the vocabulary the
    /// registry row describes would not agree, so nothing loads.
    TokenizerMismatch { expected: String, actual: String },
    /// The assets are present and hash correctly but the runtime refused
    /// them (malformed weights, unsupported pooling, dimension disagreement).
    LoadFailed(String),
    /// The loaded model failed while encoding (runtime error, wrong output
    /// dimension, or a batch that came back with the wrong count).
    InferenceFailed(String),
    /// The model's compile met a Neural Engine refusal: discarded, never
    /// used; the engine load is retried later.
    EngineRefused(String),
    /// A model load, a shape's first session or a run did not return within
    /// its bound. The caller got this error at the bound; the runtime call
    /// itself is left running, since it cannot be cancelled. The text names
    /// the model (the asset for a first load), the step and the bound. An
    /// overrun is never retried and is never an engine refusal: classifiers
    /// match this variant, never the text.
    DeadlineExceeded(String),
    /// The model was marked dead by a run, first-session or fall-back load
    /// overrun, or by a runtime error its run returned; no runtime call was made. The text names the
    /// model and the cause, never the runtime error's own text; classifiers
    /// match this variant, never the text, so a dead model is never an engine
    /// refusal. Dead is final for that loaded model.
    ModelDead(String),
}

impl fmt::Display for EncoderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EncoderError::ModelUnavailable(s) => write!(f, "encoder model unavailable: {s}"),
            EncoderError::TokenizerMismatch { expected, actual } => write!(
                f,
                "encoder tokenizer mismatch: expected sha256 {expected}, vocab.txt hashes {actual}"
            ),
            EncoderError::LoadFailed(s) => write!(f, "encoder load failed: {s}"),
            EncoderError::InferenceFailed(s) => write!(f, "encoder inference failed: {s}"),
            EncoderError::EngineRefused(s) => write!(f, "encoder engine refused: {s}"),
            EncoderError::DeadlineExceeded(s) => write!(f, "encoder deadline exceeded: {s}"),
            EncoderError::ModelDead(s) => write!(f, "encoder model dead: {s}"),
        }
    }
}

impl std::error::Error for EncoderError {}
