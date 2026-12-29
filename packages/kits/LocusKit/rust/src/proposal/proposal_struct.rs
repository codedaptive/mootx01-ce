use crate::estate_types::LatticeAnchor;

/// A proposed change to the substrate, awaiting confirmation.
///
/// Equality is derived and compares every field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    /// Stable identifier. Row identity is a UUID per cookbook I-29;
    /// callers supply it explicitly.
    pub id: String,

    /// Identifier of the row this proposal acts on — the `RowReference`
    /// of cookbook §10.7's `propose(target:…)`. Empty for a
    /// brand-new-object proposal (target object type `NoneBrandNew`).
    pub target_row_id: String,

    /// Free-form explanation of why this proposal was generated — the
    /// `justification` of cookbook §10.7. `None` for automated-threshold
    /// proposals that carry no rationale.
    pub justification: Option<String>,

    /// The adjective set this proposal would apply to its target if
    /// accepted — the `candidate_state` of cookbook §10.7. Encoded in
    /// the same adjective bitmap layout as `Drawer::adjective_bitmap`.
    pub candidate_state: i64,

    /// The proposal's lattice anchor — required on every row per
    /// cookbook §2.7 (I-16). Proposals are anchored to their target's
    /// anchor. `udc_code` must be non-empty at storage; `add_proposal`
    /// rejects an empty anchor with `LocusKitError::InvalidContent`.
    pub lattice_anchor: LatticeAnchor,

    /// Adjective bitmap encoding the proposal's own lifecycle state,
    /// trust, sensitivity, exportability per cookbook §2.3.
    pub adjective_bitmap: i64,

    /// Operational bitmap encoding proposal kind, target object type,
    /// confirmation source, generated-by class, confidence bucket per
    /// cookbook §2.4. See `proposal_operational.rs`.
    pub operational_bitmap: i64,

    /// Provenance bitmap per `provenance.rs`.
    pub provenance_bitmap: i64,

    /// When this proposal was filed, as epoch milliseconds. The SQLite column is
    /// TEXT ISO8601 per the fleet rule.
    pub filed_at: i64,
}
