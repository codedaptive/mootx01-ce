// corpus_index_unit_policy.rs: `CorpusIndexUnitPolicy`, what one derived index entry covers.

/// The index-unit policy: what one derived index entry covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpusIndexUnitPolicy {
    /// One index unit per canonical content row — the DEFAULT everywhere
    /// and the ONLY policy attached mode accepts.
    WholeContent,
    #[cfg(feature = "standalone-passages")]
    /// Standalone-only: optional token-window passages (versioned CorpusKit
    /// tokenizer + overlap, never a character-count threshold). This variant
    /// is absent from the GLK/MOOTx01 dependency build.
    TokenWindows {
        window_tokens: usize,
        overlap_tokens: usize,
    },
}
