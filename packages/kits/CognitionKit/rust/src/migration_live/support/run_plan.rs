use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use super::{origin, plan, NOW};
use crate::migration_live::LiveRecipeSubstrate;
use crate::migration_orchestration::{run_migration_benchmark, CoreReport};

/// Run one plan over `entries` on an existing estate. Each call builds its own
/// `LiveRecipeSubstrate`, so runs on one coordinator share the parent estate and the
/// branch registry. That is how a test holds a disqualified branch and a clean
/// branch at once.
pub(in crate::migration_live) fn run_plan(
    coord: &mut EstateCoordinator,
    h: EstateHandle,
    name: &str,
    entries: &[(&str, &str)],
) -> CoreReport {
    let mut sub = LiveRecipeSubstrate::new(coord, h, NOW);
    run_migration_benchmark(&mut sub, &[plan(name)], &origin(entries), NOW).expect("run")
}
