// impact_posting.rs: `ImpactPosting`, one row of a SPLADE-style impact list.

/// One row in a SPLADE-style impact list.
///
/// `impact` is a quantised integer — never f32 on the query path.
/// The integer-only contract is required by the binary/integer
/// conformance gate (four-way: Swift scalar, Swift Metal, Rust scalar,
/// Rust BLAS/NEON).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImpactPosting {
    pub item_id: String,
    /// Quantised impact score. Larger = stronger signal.
    pub impact: i32,
}

impl ImpactPosting {
    pub fn new(item_id: impl Into<String>, impact: i32) -> Self {
        ImpactPosting {
            item_id: item_id.into(),
            impact,
        }
    }
}
