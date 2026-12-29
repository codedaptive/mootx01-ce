// temporal_causality_fold/temporal_causality_key.rs
//
// `TemporalCausalityKey`.

use super::TemporalFieldCoord;

// ---------------------------------------------------------------------------
// Output type
// ---------------------------------------------------------------------------

/// A directional lag-bucketed key for the T matrix, as produced by
/// TemporalCausalityFold. Maps to MatrixTemporalKey in GeniusLocusKit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TemporalCausalityKey {
    pub source: TemporalFieldCoord,
    pub target: TemporalFieldCoord,
    /// Log-spaced lag bucket in minutes: one of {1,2,4,8,16,32,64,128}.
    pub lag_bucket: i32,
}
