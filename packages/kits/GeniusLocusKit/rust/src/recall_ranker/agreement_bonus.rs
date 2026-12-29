// AGREEMENT_BONUS: the Weighted formula's fixed signal-agreement bonus magnitude.

/// The fixed signal-agreement bonus magnitude of the `Weighted` formula
/// (`budget.agreement × 0.05 × popcount(source_mask) / 5`); the pinned bonus
/// is capped at the same value.
pub const AGREEMENT_BONUS: f32 = 0.05;
