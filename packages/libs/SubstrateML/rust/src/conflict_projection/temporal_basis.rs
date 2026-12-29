//! `TemporalBasis`: a claim's validity basis.

// ---------------------------------------------------------------------------
// Time
// ---------------------------------------------------------------------------

/// Validity basis (SUBSTRATEML_SPEC §5.27, Time semantics). `Unknown` is
/// distinct from all-time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemporalBasis {
    Point { epoch_seconds: i64 },
    Interval { from: i64, to: i64 },
    Unknown,
}
