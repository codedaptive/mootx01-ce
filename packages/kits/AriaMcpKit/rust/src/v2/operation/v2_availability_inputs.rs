use std::collections::BTreeSet;

/// Build, lane, and capability inputs used to select a v2 catalog.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct V2AvailabilityInputs {
    pub build_id: String,
    pub enabled_features: BTreeSet<String>,
    pub visible_lanes: BTreeSet<String>,
    pub capabilities: BTreeSet<String>,
}
