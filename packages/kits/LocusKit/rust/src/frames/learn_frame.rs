/// Slots for the `learn` verb. Per spec § 7.8.2
/// (`LearnFrame { source, handle, mode, refresh_policy }`).
///
/// `learn` brings an authoritative external reference into the estate. The
/// reference's genuine lattice anchor comes from `source` — a
/// `SourceCatalogEntry` carries the source's classified lattice position,
/// which every reference learned from it inherits. This is how `learn`
/// derives a real anchor instead of fabricating a sentinel from a bare
/// handle.
#[derive(Debug, Clone)]
pub struct LearnFrame {
    /// The source this reference is learned from. Carries the genuine
    /// lattice anchor the learned reference inherits. `Estate::learn`
    /// catalogs it (keyed by `source.handle`) if no entry exists yet.
    pub source: crate::source_catalog_entry::SourceCatalogEntry,

    /// The reference handle — the URI / locator the learned reference
    /// points at. Distinct from `source.handle`. Must be non-empty;
    /// `Estate::learn` rejects an empty handle with
    /// `LocusKitError::InvalidContent`.
    pub handle: String,

    /// Whether the reference is held by pointer or its content was
    /// ingested. Encoded into the operational bitmap (cookbook § 2.4
    /// bit 12).
    pub mode: crate::learned_reference::LearnMode,

    /// How often the reference is re-grounded against its source. Encoded
    /// into the operational bitmap (cookbook § 2.4 bits 0–5).
    pub refresh_policy: crate::learned_reference::RefreshPolicy,
}
