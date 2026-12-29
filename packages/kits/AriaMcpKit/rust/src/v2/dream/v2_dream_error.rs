#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2DreamError {
    Unavailable,
    OutcomeUnverified,
    /// Caller-supplied argument is out of range.  Converts to -32602, never
    /// a refusal envelope.
    InvalidArgument(String),
}
