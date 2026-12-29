use genius_locus_kit::branches::BranchId;
use uuid::Uuid;

use crate::migration_orchestration::CoreReport;

/// The typed branch id that the run reported for `plan_name`.
pub(in crate::migration_live) fn branch_of(report: &CoreReport, plan_name: &str) -> BranchId {
    let id = report
        .plan_results
        .iter()
        .find(|p| p.name == plan_name)
        .map(|p| p.branch_id.clone())
        .expect("plan result");
    Uuid::parse_str(&id).expect("uuid")
}
