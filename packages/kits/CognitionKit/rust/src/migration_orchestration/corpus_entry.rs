/// A captured entry keyed by its minted drawer id — what `benchmark`
/// scores against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusEntry {
    pub id: String,
    pub content: String,
}
