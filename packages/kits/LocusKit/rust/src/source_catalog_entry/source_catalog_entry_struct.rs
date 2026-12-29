use super::SourceKind;
use crate::estate_types::LatticeAnchor;

/// One cataloged source. `learn` takes each learned reference's lattice anchor
/// from this row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCatalogEntry {
    /// Stable source identifier — the value a `LearnedReference` carries in
    /// `source_catalog_id`. Row identity is a UUID per cookbook I-29.
    pub id: String,

    /// What class of source this is.
    pub kind: SourceKind,

    /// The canonical locator for the source itself (domain, corpus root, or
    /// estate URI). Indexed (`idx_source_catalog_handle`).
    pub handle: String,

    /// The source's genuine lattice anchor — required and non-empty per
    /// cookbook § 2.7 (I-16). `add_source_catalog_entry` rejects an empty
    /// `udc_code`. Every `LearnedReference` learned from this source
    /// inherits this anchor; it is never a fabricated sentinel.
    pub lattice_anchor: LatticeAnchor,

    /// When this source was first cataloged. Epoch seconds; the SQLite
    /// column is TEXT ISO8601 per the fleet date rule.
    pub first_seen: i64,

    /// The agent or process that cataloged this source.
    pub added_by: String,
}
