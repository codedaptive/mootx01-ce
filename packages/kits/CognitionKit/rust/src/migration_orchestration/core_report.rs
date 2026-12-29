use crate::migration_ranking::{DisqualifiedCore, RankedPlan};

use super::PlanResultCore;

/// The assembled orchestration report.
#[derive(Debug, Clone, PartialEq)]
pub struct CoreReport {
    pub plan_results: Vec<PlanResultCore>,
    pub rankings: Vec<RankedPlan>,
    pub disqualified: Vec<DisqualifiedCore>,
    pub winner: Option<String>,
}
