// SpanRerankError: an error from the encoder or the span-row reader.

/// Error from the encoder or the span-row reader. The coordinator treats any
/// error as "stage degraded, lexical order stands" (sheet §7 failure contract).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanRerankError(pub String);

impl std::fmt::Display for SpanRerankError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "span rerank: {}", self.0)
    }
}

impl std::error::Error for SpanRerankError {}
