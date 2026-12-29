use crate::estate_types::LatticeAnchor;

/// A graph-edge noun linking two locations.
///
/// The three i64 bitmaps (`adjective_bitmap`, `operational_bitmap`,
/// `provenance_bitmap`) carry the typed-axis state defined in `adjectives.rs`,
/// `association_operational.rs`, and `provenance.rs` respectively.
/// Equality compares every field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Association {
    /// Stable identifier. Row identity is a UUID per cookbook I-29. The caller
    /// supplies the id; this type does not check its format.
    pub id: String,

    /// Wing of the source endpoint.
    pub source_wing: String,

    /// Room of the source endpoint.
    pub source_room: String,

    /// Drawer id at the source endpoint, when the association links a
    /// specific drawer. `None` means the room itself.
    pub source_drawer_id: Option<String>,

    /// Wing of the target endpoint.
    pub target_wing: String,

    /// Room of the target endpoint.
    pub target_room: String,

    /// Drawer id at the target endpoint. `None` means the room itself.
    pub target_drawer_id: Option<String>,

    /// Free-form descriptor for the association. Domain-specific; LocusKit
    /// does not validate against a closed catalogue. Unlike `Tunnel`, an
    /// association carries no typed `kind` vocabulary — the operational
    /// bitmap carries its semantics.
    pub label: String,

    /// The association's lattice anchor — required on every row per
    /// cookbook §2.7 (I-16). An association is anchored to the
    /// lattice-midpoint of its endpoints. `udc_code` must be non-empty at
    /// storage; `add_association` rejects an empty anchor with
    /// `LocusKitError::InvalidContent`.
    pub lattice_anchor: LatticeAnchor,

    /// Cross-row adjective bitmap (state, sensitivity, exportability,
    /// trust per cookbook §2.3). Stored as a single Int64 column.
    pub adjective_bitmap: i64,

    /// Per-noun operational bitmap (cookbook §2.4, association layout).
    /// Accessors in `association_operational/association_accessors.rs` decode the
    /// signal-sources-seen bitset, decay class, and arity.
    pub operational_bitmap: i64,

    /// Provenance bitmap (cookbook §2.5). Captures source type, channel,
    /// confirmation, confidence, and sensitivity at row birth.
    pub provenance_bitmap: i64,

    /// Name of the agent or process that filed this association.
    pub added_by: String,

    /// When the association was added. Epoch milliseconds; the SQLite column is
    /// TEXT ISO8601 per the fleet rule.
    pub filed_at: i64,

    /// When this association was tombstoned, if it has been. Reserved for
    /// the Rev 2.0 soft-delete workflow.
    pub tombstoned_at: Option<i64>,

    /// Batch identifier used for receipt-based rollback of a tombstone.
    /// Reserved for the Rev 2.0 soft-delete workflow.
    pub removed_by_batch: Option<String>,
}
