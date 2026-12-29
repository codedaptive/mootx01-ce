use crate::estate_types::LatticeAnchor;

/// A learned-reference noun.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LearnedReference {
    /// Stable identifier. Row identity is a UUID per cookbook I-29.
    pub id: String,

    /// Reference to the `SourceCatalogEntry` this reference was learned from
    /// (spec § 7.8.2 `source`). Stored as the catalog entry's identifier.
    pub source_catalog_id: String,

    /// The reference handle — the URI / locator string (spec `handle`).
    pub handle: String,

    /// Required lattice anchor (cookbook § 2.7 / I-16). `add_learned_reference`
    /// rejects an empty `udc_code`.
    pub lattice_anchor: LatticeAnchor,

    /// Cross-row adjective bitmap (cookbook § 2.3).
    pub adjective_bitmap: i64,

    /// Per-noun operational bitmap (cookbook § 2.4, LearnedReference layout).
    pub operational_bitmap: i64,

    /// Provenance bitmap (cookbook § 2.5).
    pub provenance_bitmap: i64,

    /// Name of the agent or process that filed this reference.
    pub added_by: String,

    /// When the reference was learned. Epoch milliseconds; the SQLite column is
    /// TEXT ISO8601 per the fleet rule.
    pub filed_at: i64,

    /// When this reference was tombstoned, if it has been (Rev 2.0 reserve).
    pub tombstoned_at: Option<i64>,

    /// Batch identifier for receipt-based rollback of a tombstone.
    pub removed_by_batch: Option<String>,
}
