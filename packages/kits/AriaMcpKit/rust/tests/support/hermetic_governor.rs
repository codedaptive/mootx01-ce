//! The hermetic governor builder shared by the unit program's governor tests: an
//! `AutonomicGovernor` whose pool reducer writes to a private scratch pool, never
//! the real user pool.

use std::sync::Arc;

use crate::scratch::ScratchDir;

use aria_mcp::estate_registry::EstateRegistry;
use neuron_kit::autonomic_governor::AutonomicGovernor;

/// Per-call isolated pool paths so the governor's reducer never reads or writes
/// the real user pool. Each call gets its own scratch
/// directory, named with a PID and a UUID, so no `LATTICE_POOL_DIR` mutation is
/// needed (that would race across parallel test threads). The returned guard owns
/// the directory: the caller binds it for the whole test, and dropping it removes
/// the pool.
fn isolated_pool_paths() -> (ScratchDir, std::path::PathBuf, std::path::PathBuf) {
    let scratch = ScratchDir::new("mootx01-testpool");
    let pool_dir = scratch.join("pool");
    std::fs::create_dir_all(&pool_dir).unwrap();
    let artifact = scratch.join("WordClassTable.json");
    (scratch, pool_dir, artifact)
}

/// Build a governor whose pool reducer targets a private temp dir instead of
/// the real user pool. The 300_000 ms topology and
/// 0 ms pool-reduce cadences mirror `new`'s production defaults, so behaviour is
/// identical to `new` except for the pool location. Returns the pool's
/// `ScratchDir` first; the caller binds it for the whole test, so the pool
/// outlives the governor that writes to it.
pub(crate) fn hermetic_governor(registry: &EstateRegistry) -> (ScratchDir, AutonomicGovernor) {
    let (scratch, pool_dir, artifact) = isolated_pool_paths();
    let governor = AutonomicGovernor::new_for_testing_with_pool(
        Arc::clone(&registry.coord),
        registry.default.handle,
        300_000,
        None,
        0,
        pool_dir,
        artifact,
    );
    (scratch, governor)
}
