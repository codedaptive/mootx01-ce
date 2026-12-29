// Outcome of one geometry normalization run.

/// Outcome of one geometry normalization run.
#[derive(Debug, Clone)]
pub struct GeometryNormalizationReport {
    /// True when the normalization swap ran (reserve was nonzero).
    pub normalized: bool,
    /// The reserve value found before normalization; 0 for pass-through runs.
    pub reserve_bytes_before: i32,
    /// Wall-clock duration in seconds; 0.0 for no-ops.
    pub duration_seconds: f64,
}

impl GeometryNormalizationReport {
    pub(super) fn no_op() -> Self {
        Self {
            normalized: false,
            reserve_bytes_before: 0,
            duration_seconds: 0.0,
        }
    }
}
