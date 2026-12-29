use super::ModelComputeUnit;

/// Where a hosted model's load landed: its unit, and why it is off the unit it
/// prefers (`None` when on it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostedPlacement {
    /// The unit the model loaded on.
    pub unit: ModelComputeUnit,
    /// Why it is off the unit it prefers; `None` on it.
    pub fallback_reason: Option<String>,
}
