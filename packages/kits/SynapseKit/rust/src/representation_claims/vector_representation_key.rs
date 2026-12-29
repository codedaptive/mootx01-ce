//! `VectorRepresentationKey`: the identity of one stored vector representation.

/// One representation key: the identity of a stored vector representation,
/// independent of which items carry it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VectorRepresentationKey {
    pub model_id: String,
    pub model_version: String,
    /// Lane position (0 = binary engram, 1 = dense float by CorpusKit
    /// convention).
    pub vector_index: u32,
}

impl VectorRepresentationKey {
    pub fn new(
        model_id: impl Into<String>,
        model_version: impl Into<String>,
        vector_index: u32,
    ) -> Self {
        VectorRepresentationKey {
            model_id: model_id.into(),
            model_version: model_version.into(),
            vector_index,
        }
    }
}
