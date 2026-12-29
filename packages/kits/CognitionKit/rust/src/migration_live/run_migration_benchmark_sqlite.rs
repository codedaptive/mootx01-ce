use std::sync::Arc;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use crate::error::{RecipeRunError, SubstrateError};
use crate::migration_orchestration::{run_migration_benchmark, CoreReport, OriginEntry, PlanInput};

use super::LiveRecipeSubstrate;

// ---------------------------------------------------------------------------
// Production entry point — SQLite-backed estate
// ---------------------------------------------------------------------------

/// Open a WAL-mode SQLite estate at `db_path` and run the migration-benchmark
/// recipe against it. Returns `(CoreReport, EstateCoordinator, EstateHandle)`, so
/// the caller can continue into the human-gated confirmation step.
///
/// This is the production entry point. It wires a SQLite-backed
/// `EstateCoordinator` into `run_migration_benchmark`. Its arguments are:
///
/// - `db_path` — filesystem path for the SQLite database file (created if
///   absent); WAL-mode, `busy_timeout_secs = 5.0`.
/// - `owner_id` — owner identifier forwarded to `OwnerCredentials::new`.
/// - `now` — the caller's clock in epoch milliseconds (i64). It reaches
///   `SqliteDrawerStore::from_path`, `LiveRecipeSubstrate::new` and
///   `run_migration_benchmark` unchanged, and every callee takes it as
///   milliseconds: branch derivation, the branch capture (`filed_at`,
///   `event_time`), promote, discard and the benchmark `evaluated_at`. Only the
///   recipe-run telemetry `ts` is `now / 1000` (seconds). The call path reads no
///   wall clock.
/// - `plans` — candidate migration plans (`PlanInput` slice).
/// - `origin` — origin corpus entries (`OriginEntry` slice).
///
/// The call sequence is: `SqliteDrawerStore::from_path` →
/// `EstateCoordinator::open(Arc<dyn DrawerStore>, ...)` →
/// `LiveRecipeSubstrate::new` → `run_migration_benchmark`. Errors from any
/// step propagate as `RecipeRunError`.
///
/// `confirm_migration_promotion` takes `coord` and `report` for the human-gated
/// second step (B-3). `confirm_migration_promotion_by_id` takes `coord` and the
/// winner and discard branch ids directly, with no `report`.
pub fn run_migration_benchmark_sqlite(
    db_path: &str,
    owner_id: &str,
    now: i64,
    plans: &[PlanInput],
    origin: &[OriginEntry],
) -> Result<(CoreReport, EstateCoordinator, EstateHandle), RecipeRunError> {
    // Open the durable WAL-mode SQLite store. busy_timeout_secs = 5.0 suits a
    // single-process estate. The store survives process restarts.
    let store = SqliteDrawerStore::from_path(db_path, now, None, 5.0)
        .map_err(|e| SubstrateError::new("open_sqlite", format!("{e:?}")))?;
    // Erase the concrete backend type behind Arc<dyn DrawerStore>, which the
    // coordinator's `open` takes.
    let store_arc: Arc<dyn DrawerStore> = Arc::new(store);
    let mut coord = EstateCoordinator::new();
    let owner = OwnerCredentials::new(owner_id);
    // The zoom window spans 0 to i64::MAX, the no-zoom default.
    let handle = coord
        .open(store_arc, owner, 0, i64::MAX)
        .map_err(|e| SubstrateError::new("open_estate", format!("{e:?}")))?;
    let mut sub = LiveRecipeSubstrate::new(&mut coord, handle, now);
    let report = run_migration_benchmark(&mut sub, plans, origin, now)?;
    Ok((report, coord, handle))
}
