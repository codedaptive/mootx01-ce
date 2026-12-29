// temporal_causality_fold/lag_buckets.rs
//
// `LAG_BUCKETS`.

// ---------------------------------------------------------------------------
// The fold
// ---------------------------------------------------------------------------

/// Log-spaced lag bucket boundaries in minutes (cookbook §6.4).
/// Must mirror MatrixTier.lagBuckets exactly.
pub const LAG_BUCKETS: [i32; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
