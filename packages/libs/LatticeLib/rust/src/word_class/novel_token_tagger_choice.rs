// word_class/novel_token_tagger_choice.rs — NovelTokenTaggerChoice, the estate's novel-token tagger.

// ---------------------------------------------------------------------------
// NovelTokenTaggerChoice
// ---------------------------------------------------------------------------

/// Estate-creation-time selection of the novel-token tagger.
///
/// Mirrors `persistence_kit::NovelTokenTaggerChoice` in PersistenceKit. The
/// two-enum pattern is required because PersistenceKit is upstream of
/// LatticeLib in the dependency topology; consumers bridge between them
/// with a trivial match at the GLK/NeuronKit boundary.
///
/// On Rust, `NlTagger` is a schema-parity variant only. The tagging
/// function `word_class_with_tagger` treats it as HMM because the crate
/// has no NaturalLanguage binding on any target, macOS included.
/// `EstateConfiguration::new_with_tagger` in PersistenceKit rejects
/// `NlTagger` with `StorageError::InvalidConfiguration`, so this path is
/// reached only for configurations written elsewhere and read back here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NovelTokenTaggerChoice {
    /// Deterministic HMM/Viterbi — the default and cross-port baseline.
    Hmm,
    /// Apple NLTagger — schema-parity variant only on Rust.
    /// Treated as HMM when reached in the Rust tagging path (NaturalLanguage
    /// not available). Rejected at estate construction by PersistenceKit.
    NlTagger,
}
