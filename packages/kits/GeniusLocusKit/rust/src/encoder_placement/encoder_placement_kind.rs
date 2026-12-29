//! The encoder seam a placement report describes: span or cross.

/// Which encoder seam a report describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncoderPlacementKind {
    /// The span encoder (recall rerank and the span-encode duty).
    Span,
    /// The cross encoder (the retrieval-time pair classifier).
    Cross,
}

impl EncoderPlacementKind {
    /// The wire value: `span` or `cross`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Span => "span",
            Self::Cross => "cross",
        }
    }
}
