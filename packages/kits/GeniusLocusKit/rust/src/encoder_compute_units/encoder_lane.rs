//! The lane an encoder serves: recall or bulk.

/// The lane an encoder serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EncoderLane {
    /// Interactive recall: query encoding and the applied rerank.
    Recall,
    /// The bulk lanes: span and fact-vector encoding, whole-pool cross scoring.
    Bulk,
}

impl EncoderLane {
    /// The wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Recall => "recall",
            Self::Bulk => "bulk",
        }
    }
}
