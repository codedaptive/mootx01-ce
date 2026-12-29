// external_entry.rs: one entry of an external reference corpus.

/// A single entry in an external reference corpus used for migration
/// benchmarking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalEntry {
    /// Stable identifier from the source system.
    pub id: String,
    /// Verbatim text — the basis for the derived recall query.
    pub content: String,
    /// Classification tags carried from the source system.
    pub tags: Vec<String>,
}

impl ExternalEntry {
    pub fn new(
        id: impl Into<String>,
        content: impl Into<String>,
        tags: Vec<String>,
    ) -> Self {
        ExternalEntry {
            id: id.into(),
            content: content.into(),
            tags,
        }
    }
}
