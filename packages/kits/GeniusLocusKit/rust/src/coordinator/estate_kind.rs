//! `EstateKind`: Kind of estate to provision.

// MARK: - GLK_PROVISION_001 types

/// Kind of estate to provision. Controls which sub-stores GLK wires on
/// `provision`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateKind {
    /// Full composition: LocusKit + VectorStore + Corpus.
    Glk,
    /// LocusKit core + Corpus only. No standalone VectorStore.
    CorpusOnly,
    /// LocusKit only. No Corpus, no VectorStore.
    LocusOnly,
}

impl EstateKind {
    /// Render the kind as the raw-value prefix stored in the manifest's
    /// `framework_profile` field.
    pub fn raw_value(&self) -> &'static str {
        match self {
            EstateKind::Glk        => "GLK",
            EstateKind::CorpusOnly => "CorpusOnly",
            EstateKind::LocusOnly  => "LocusOnly",
        }
    }
}
