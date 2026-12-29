/// Errors raised while parsing MemPalace tool responses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PalaceResponseError {
    /// No text block carried parseable JSON with the expected key.
    MissingField(String),
}

impl std::fmt::Display for PalaceResponseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PalaceResponseError::MissingField(k) => {
                write!(f, "MemPalace response missing field: {k}")
            }
        }
    }
}

impl std::error::Error for PalaceResponseError {}
