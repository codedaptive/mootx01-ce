// decay/decaying_matrix.rs
//
// `DecayingMatrix`: A rectangular floating-point matrix, stored as a flat row-major `Vec<f64>`.

/// A rectangular floating-point matrix, stored as a flat
/// row-major `Vec<f64>`.
#[derive(Debug, Clone)]
pub struct DecayingMatrix {
    pub rows: usize,
    pub cols: usize,
    pub values: Vec<f64>,
    /// Half-life in seconds.
    pub half_life_seconds: f64,
    /// HLC physical_time (in seconds) of the last decay step.
    pub last_decay_time_seconds: i64,
}
