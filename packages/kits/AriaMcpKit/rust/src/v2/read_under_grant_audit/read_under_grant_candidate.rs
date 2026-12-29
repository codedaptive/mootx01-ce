use locus_kit::adjectives::AdjectiveSensitivity;

/// One drawer a read is about to serve: its stored id and its own adjective
/// sensitivity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadUnderGrantCandidate {
    pub id: String,
    pub sensitivity: AdjectiveSensitivity,
}
