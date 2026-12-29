use serde::{Deserialize, Serialize};

/// Who initiates a verb.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Flow {
    CallerDriven,
    SubstrateDriven,
    GroundingDriven,
}

#[cfg(test)]
#[path = "flow_tests.rs"]
mod tests;
