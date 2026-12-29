use serde::{Deserialize, Serialize};
use super::ModelComputeUnit;

/// Where one model loaded on the compute ladder: the unit it asked for, the
/// unit it loaded on, and why it is lower when it is. The serde keys are the
/// wire's (`model`, `requestedUnit`, `unit`, `fallbackReason`), the record a
/// worker child sends in `placements`. Swift twin: `ModelPlacement`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelPlacement {
    /// The model's name as its loader logs it.
    pub model: String,
    /// The unit the load preferred.
    pub requested_unit: ModelComputeUnit,
    /// The unit the load succeeded on.
    pub unit: ModelComputeUnit,
    /// Each refused rung as `<unit>: <first line of its error>`, joined by
    /// `; `; none on the preferred unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_reason: Option<String>,
}

impl ModelPlacement {
    /// Whether the model loaded below its preferred unit.
    pub fn fell_back(&self) -> bool {
        self.fallback_reason.is_some()
    }
}
