// temporal_causality_fold/temporal_field_coord.rs
//
// `TemporalFieldCoord`.

// ---------------------------------------------------------------------------
// Input types
// ---------------------------------------------------------------------------

/// A field-value coordinate as seen by TemporalCausalityFold.
/// Maps to MatrixValueCoord in GeniusLocusKit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TemporalFieldCoord {
    /// Field identifier — same string as UnifiedAuditEntry.field_path.
    pub field_path: String,
    /// Stable string representation of the after-value. Encoding:
    ///   bitmap v  → "bitmap:{v}"
    ///   string s  → "string:{s}"
    ///   integer v → "integer:{v}"
    ///   bytes     → "bytes:{count}:..."
    ///   null      → "null"
    pub value_repr: String,
}
