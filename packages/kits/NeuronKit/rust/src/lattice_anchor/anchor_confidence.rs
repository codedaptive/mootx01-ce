// lattice_anchor/anchor_confidence.rs
//
// The `AnchorConfidence` enum.

/// Confidence values mapped to the 6-bit provenance confidence
/// field's value set. Provided as a convenience for the
/// linguistic pipeline implementation; mirrors cookbook section
/// 2.5.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AnchorConfidence {
    Null = 0,
    Low = 16,
    Medium = 32,
    High = 48,
    Verified = 56,
}
