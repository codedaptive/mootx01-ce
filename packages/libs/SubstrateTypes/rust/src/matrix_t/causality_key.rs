/// Key for one T-matrix cell: an ordered (source, target) field-value pair
/// plus a lag bucket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CausalityKey {
    /// Source field index, 0..63.
    pub source_field: u8,
    /// Source field value, 0..63 (I-15).
    pub source_value: u8,
    /// Target field index, 0..63.
    pub target_field: u8,
    /// Target field value, 0..63 (I-15).
    pub target_value: u8,
    /// Lag bucket index, 0..7 (see `MatrixT::lag_bucket`).
    pub lag_bucket: u8, // 0..7
}
