/// Errors raised while decoding an envelope from stored drawer content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvelopeDecodeError {
    /// The content carried an open marker whose version is unknown. Carries
    /// the offending version (loud failure, never a silent drop).
    UnsupportedVersion(i64),
    /// The open marker was present but the close marker was not.
    Unterminated,
    /// The bytes between the markers were not valid envelope JSON.
    MalformedJson(String),
}

impl std::fmt::Display for EnvelopeDecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnvelopeDecodeError::UnsupportedVersion(v) => {
                write!(f, "unsupported envelope version {v}")
            }
            EnvelopeDecodeError::Unterminated => write!(f, "unterminated envelope"),
            EnvelopeDecodeError::MalformedJson(m) => write!(f, "malformed envelope JSON: {m}"),
        }
    }
}

impl std::error::Error for EnvelopeDecodeError {}
