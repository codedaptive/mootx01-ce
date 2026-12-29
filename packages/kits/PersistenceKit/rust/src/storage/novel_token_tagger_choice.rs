//! `NovelTokenTaggerChoice`: the estate-creation-time novel-token tagger selection (Layer-2a).


/// Estate-creation-time selection of the novel-token tagger (Layer-2a).
///
/// This choice is fixed at estate creation. Changing it after creation is not
/// supported: there is no re-tagging migration.
///
/// # Rust constraint
///
/// `NlTagger` is an **invalid** selection on Rust: the Apple
/// `NaturalLanguage` framework is not available outside the Apple ecosystem.
/// The variant exists in this enum so an estate configuration stored by the
/// Swift port can be read by the Rust port, but it cannot be **constructed**
/// via the safe `EstateConfiguration::new` or
/// `EstateConfiguration::new_with_tagger` entry points on Rust.
/// `new_with_tagger(NlTagger)` returns `StorageError::InvalidConfiguration`.
/// `new` defaults to `Hmm`.
///
/// # Federation caller duty
///
/// An estate tagged with `NlTagger` produces novel-token classifications that
/// differ from `Hmm` estates. Federating such an estate with a Rust or
/// HMM-configured estate corrupts concept-bag recall. The storage layer does
/// not enforce this: a caller that syncs estates across taggers must refuse the
/// pair itself. Enforcement is tracked on SYNC_GO_LIVE.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NovelTokenTaggerChoice {
    /// Deterministic HMM/Viterbi tagger — the default and cross-port baseline.
    ///
    /// Safe on all platforms and federatable with all other `Hmm` estates.
    // HMM is the cross-platform default.
    #[default]
    Hmm,

    /// Apple NaturalLanguage `NLTagger` — Apple-only.
    ///
    /// This variant exists so a configuration stored by the Swift port can be
    /// read. It is an
    /// **invalid** active selection on Rust. `EstateConfiguration::new_with_tagger`
    /// returns `StorageError::InvalidConfiguration` when called with this value.
    /// A stored `NlTagger` row surfaces that variant when read here; the Rust
    /// tagging path falls back to `Hmm` because no NaturalLanguage framework is
    /// available.
    NlTagger,
}
