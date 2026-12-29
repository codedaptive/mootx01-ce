#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum FactExtractionError {
    #[error("extractor unavailable: {0}")]
    Unavailable(String),
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("inference failed: {0}")]
    InferenceFailed(String),
    #[error("malformed response: {0}")]
    MalformedResponse(String),
    #[error("needs subdivision: {0}")]
    NeedsSubdivision(String),
    #[error("extractor timed out: {0}")]
    TimedOut(String),
}
