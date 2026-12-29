//! The walk-recall ladder's stop threshold: `is_confident` compares Stage 1's topGap against it.

/// Stop threshold: Stage 1 is confident when `topGap` reaches this value. Copied
/// from `RecallDiscrimination.HIGH_MARGIN` in AriaMcpKit. Update this constant if
/// HIGH_MARGIN changes.
pub const STOP_THRESHOLD: f64 = 0.25;
