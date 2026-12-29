use super::*;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct FactCoverage {
    pub eligible_sources: usize, pub completed_with_facts: usize, pub completed_empty: usize,
    pub filtered_negative: usize, pub partial: usize, pub rejected: usize, pub failed: usize,
    pub unsupported: usize, pub deferred: usize, pub legacy_unknown: usize, pub complete: bool,
}
