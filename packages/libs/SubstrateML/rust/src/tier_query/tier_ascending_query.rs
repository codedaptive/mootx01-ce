// tier_query/tier_ascending_query.rs
//
// `TierAscendingQuery`.

use substrate_types::hlc::HLC;

use crate::dp_or_reduce::DPParameters;

use super::TargetTier;

#[derive(Debug, Clone)]
pub struct TierAscendingQuery {
    pub originating_estate: [u8; 16],
    pub primitive_name: String,
    pub primitive_input: Vec<u8>,
    pub target_tier: TargetTier,
    pub privacy_budget: DPParameters,
    pub query_hlc: HLC,
}
