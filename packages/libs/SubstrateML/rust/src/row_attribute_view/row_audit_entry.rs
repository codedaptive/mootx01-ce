// row_attribute_view/row_audit_entry.rs
//
// `RowAuditEntry`: one field write from an audit log, the factory's input.

use substrate_types::HLC;

use super::RowAuditValue;

/// One field write from an audit log. Used as input to
/// `RowAttributeView::from(audit_entries)`.
///
/// GeniusLocusKit converts `UnifiedAuditEntry` values to `RowAuditEntry`
/// values before calling the factory, keeping the dependency graph clean:
/// SubstrateML never imports GeniusLocusKit types.
#[derive(Debug, Clone)]
pub struct RowAuditEntry {
    /// The row this write belongs to (u128, UUID-sized).
    pub row_id: u128,

    /// Storage tier as a raw string (e.g. "locus", "rag").
    /// Matches `AuditTier.rawValue` from GeniusLocusKit so grouping
    /// semantics are preserved through the conversion.
    pub tier: String,

    /// Logical name of the field being written.
    pub field_path: String,

    /// Hybrid logical clock at write time. Used for latest-wins
    /// deduplication within a row's field history.
    pub hlc: HLC,

    /// The value written to this field.
    pub value: RowAuditValue,
}
