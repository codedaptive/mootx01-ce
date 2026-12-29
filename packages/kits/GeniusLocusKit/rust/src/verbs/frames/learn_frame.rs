// learn_frame.rs: the learn verb's frame.

/// Learn frame. Carries `source`, `handle`, `mode`, and `refresh_policy`.
///
/// Callers pass these slots through this frame rather than constructing
/// `LocusLearnFrame` (the locus_kit internal type) directly, which would
/// bypass the GLK verb abstraction. The coordinator maps it to
/// `LocusLearnFrame` at the dispatch boundary (same pattern as
/// `ProposeFrame` → `LocusProposeFrame`).
///
/// Field semantics:
///   - `source`: the catalog entry whose lattice anchor the learned reference
///     inherits. `Estate::learn` catalogs it if not already present.
///   - `handle`: the URI / locator of the reference. Must be non-empty.
///   - `mode`: by-reference (pointer only) vs by-ingestion (content stored).
///   - `refresh_policy`: how often the reference is re-grounded.
#[derive(Debug, Clone)]
pub struct LearnFrame {
    /// The source this reference is learned from; the learned reference
    /// inherits its lattice anchor.
    pub source: locus_kit::source_catalog_entry::SourceCatalogEntry,
    /// The reference handle — the URI / locator the learned reference points at.
    /// Must be non-empty; `estate.learn` rejects empty handles.
    pub handle: String,
    /// Whether the reference is held by pointer (ByReference) or its content
    /// was ingested (ByIngestion). Defaults to ByReference.
    pub mode: locus_kit::learned_reference::LearnMode,
    /// How often the reference is re-grounded against its source. Defaults to Weekly.
    pub refresh_policy: locus_kit::learned_reference::RefreshPolicy,
}

impl LearnFrame {
    /// Create a `LearnFrame` with `mode = ByReference` and
    /// `refresh_policy = Weekly`.
    pub fn new(
        source: locus_kit::source_catalog_entry::SourceCatalogEntry,
        handle: impl Into<String>,
    ) -> Self {
        Self {
            source,
            handle: handle.into(),
            mode: locus_kit::learned_reference::LearnMode::ByReference,
            refresh_policy: locus_kit::learned_reference::RefreshPolicy::Weekly,
        }
    }
}
