//! Where a loaded encoder runs.

mod compute_placement_display;
mod compute_placement_impl;
mod placement_unit;

pub use placement_unit::PlacementUnit;

/// The unit a model was loaded for, with the refusal that moved it off its
/// target when one did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputePlacement {
    pub unit: PlacementUnit,
    /// Why the model is not on its target unit; `None` when it is.
    pub fallback_reason: Option<String>,
    /// The runtime's name for the provider that was registered (`coreml`,
    /// `cpu`, `cuda`, ...), for the load line.
    pub provider: String,
}

#[cfg(test)]
mod tests;
