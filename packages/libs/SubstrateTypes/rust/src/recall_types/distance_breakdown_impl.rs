use super::DistanceBreakdown;

impl DistanceBreakdown {
    /// All-zero breakdown — the default when no component attribution
    /// is available.
    pub const ZERO: DistanceBreakdown = DistanceBreakdown {
        lattice_contribution: 0.0,
        fingerprint_contribution: 0.0,
        temporal_contribution: 0.0,
        bitmap_contribution: 0.0,
    };

    /// Build a breakdown from the four component contributions, in the order
    /// lattice, fingerprint, temporal, bitmap.
    pub fn new(lattice: f32, fingerprint: f32, temporal: f32, bitmap: f32) -> Self {
        Self {
            lattice_contribution: lattice,
            fingerprint_contribution: fingerprint,
            temporal_contribution: temporal,
            bitmap_contribution: bitmap,
        }
    }
}
