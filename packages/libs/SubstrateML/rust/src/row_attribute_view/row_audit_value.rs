// row_attribute_view/row_audit_value.rs
//
// `RowAuditValue`: the typed value payload of one audit-log field write.


// ---------------------------------------------------------------------------
// Input types
// ---------------------------------------------------------------------------

/// A typed value payload for a single audit-log field write.
/// The three cases are:
/// - Bitmap: each set bit position becomes a separate attribute.
/// - Integer: low byte is used as the attribute value.
/// - Null: produces no attribute and the entry is dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowAuditValue {
    /// A 64-bit bitmap. Each set bit position p becomes an attribute
    /// (field, p) in `RowAttributeView`.
    Bitmap(u64),
    /// An integer value. Low byte flows through as the attribute value.
    Integer(i64),
    /// Absent / tombstone — produces no attribute.
    Null,
}
