use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use super::{origin, plan, NOW};
use crate::migration_live::LiveRecipeSubstrate;
use crate::migration_orchestration::{run_migration_benchmark, CoreReport, PlanInput};

/// Run `names` as one multi-plan benchmark over `entries`, so the report carries a
/// `plan_results` row for each name. `run_plan` takes a single plan and cannot build
/// that report. All plans capture the same origin, so none of them loses a concept.
pub(in crate::migration_live) fn r135_run_plans(
    coord: &mut EstateCoordinator,
    h: EstateHandle,
    names: &[&str],
    entries: &[(&str, &str)],
) -> CoreReport {
    let plans: Vec<PlanInput> = names.iter().map(|name| plan(name)).collect();
    let mut sub = LiveRecipeSubstrate::new(coord, h, NOW);
    run_migration_benchmark(&mut sub, &plans, &origin(entries), NOW).expect("run")
}
