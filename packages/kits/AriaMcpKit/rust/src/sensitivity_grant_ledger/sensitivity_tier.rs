//! `SensitivityTier`: the two lockable sensitivity tiers.

/// One of the two lockable sensitivity tiers out-of-band sensitivity grants governs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensitivityTier {
    Restricted,
    Secret,
}
