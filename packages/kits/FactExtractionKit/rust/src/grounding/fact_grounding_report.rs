use super::FactGroundingRejection;
use crate::contract::GroundedFactCandidate;

#[derive(Debug, Clone, PartialEq)]
pub struct FactGroundingReport {
    pub accepted: Vec<GroundedFactCandidate>,
    pub rejected: Vec<FactGroundingRejection>,
}
