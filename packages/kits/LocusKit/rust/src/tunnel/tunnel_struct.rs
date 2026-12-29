use crate::tunnel_operational::TunnelKind;

/// A typed cross-reference between two locations.
///
/// The three Int64 bitmaps
/// (`adjective_bitmap`, `operational_bitmap`, `provenance_bitmap`)
/// carry the typed-axis state defined in `adjectives.rs`,
/// the `tunnel_operational` module, and `provenance.rs` respectively.
/// `Eq` and `Hash` are implemented manually because `order_key: Option<f64>`
/// does not auto-derive those traits. The manual impls use `f64::to_bits()`
/// for bit-exact comparison and hashing, which is correct for storage
/// round-trip equality (NaN-equality is acceptable here because the field
/// never carries NaN in practice).
#[derive(Debug, Clone)]
pub struct Tunnel {
    /// Stable identifier. Conventionally the SHA-256 of the
    /// canonicalised endpoint pair, so that A→B and B→A collapse to one id.
    /// The caller supplies the id; canonicalisation is not enforced at this layer.
    pub id: String,

    /// Wing of the source endpoint.
    pub source_wing: String,

    /// Room of the source endpoint.
    pub source_room: String,

    /// Drawer id at the source endpoint, when the tunnel targets a
    /// specific drawer. `None` means the room itself.
    pub source_drawer_id: Option<String>,

    /// Wing of the target endpoint.
    pub target_wing: String,

    /// Room of the target endpoint.
    pub target_room: String,

    /// Drawer id at the target endpoint. `None` means the room itself.
    pub target_drawer_id: Option<String>,

    /// Free-form relationship label. Domain-specific; LocusKit does
    /// not validate against a closed catalogue.
    pub label: String,

    /// Typed relationship kind from the closed spec vocabulary
    /// (Appendix A). `kind` is the indexed, finite vocabulary the
    /// retrieval layer dispatches on; `label` is the free-form
    /// human-readable companion.
    pub kind: TunnelKind,

    /// Cross-row adjective bitmap (state, sensitivity, exportability,
    /// trust per spec § 5.5). Stored as a single Int64 column.
    pub adjective_bitmap: i64,

    /// Per-noun operational bitmap (spec § 5.6, tunnel layout).
    /// Accessors in the `tunnel_operational` module decode direction,
    /// lifecycle, origin_class, strength, and has_inverse.
    pub operational_bitmap: i64,

    /// Provenance bitmap (spec § 5.7, Q1-locked layout). Captures
    /// source type, confirmation, confidence, channel, and
    /// sensitivity at row birth.
    pub provenance_bitmap: i64,

    /// Name of the agent or process that filed this tunnel.
    pub added_by: String,

    /// When the tunnel was added. Epoch seconds in the Rust port;
    /// the SQLite column is TEXT ISO8601 per the fleet rule.
    pub filed_at: i64,

    /// When this tunnel was tombstoned, if it has been. Reserved
    /// for the soft-delete workflow.
    pub tombstoned_at: Option<i64>,

    /// Batch identifier used for receipt-based rollback of a
    /// tombstone. Reserved for the soft-delete workflow.
    pub removed_by_batch: Option<String>,

    /// Fractional-index ordering key for `Parent` tunnels
    /// Siblings under the same parent sort by
    /// ascending `order_key`. `None` for non-parent tunnel kinds.
    pub order_key: Option<f64>,

    /// Forward-compat JSON extension slot (nullable `ext` column). The
    /// review-ladder endorsement ledger lives here as canonical JSON (see
    /// `tunnel_review_ledger`). `None` for tunnels that have never carried a
    /// review record. Decoded tolerantly from `Json`/`Text` read-back; unknown
    /// keys inside the JSON are preserved on rewrite.
    pub ext: Option<String>,
}
