// compute_placement_impl.rs: `impl ComputePlacement`, the on-target and fallback constructors.

use super::{ComputePlacement, PlacementUnit};

impl ComputePlacement {
    /// A model on its target unit through `provider`.
    pub fn on(unit: PlacementUnit, provider: impl Into<String>) -> Self {
        Self { unit, fallback_reason: None, provider: provider.into() }
    }

    /// A model that fell back to `unit` through `provider` because `reason`.
    pub fn fallback(unit: PlacementUnit, provider: impl Into<String>, reason: impl Into<String>) -> Self {
        Self { unit, fallback_reason: Some(reason.into()), provider: provider.into() }
    }
}
