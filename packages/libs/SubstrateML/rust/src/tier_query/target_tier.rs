// tier_query/target_tier.rs
//
// `TargetTier`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetTier {
    Peer,
    FleetAggregate,
    IndustryAggregate,
}
