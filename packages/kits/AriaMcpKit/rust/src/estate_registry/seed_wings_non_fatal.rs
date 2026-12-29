//! `seed_wings_non_fatal`: the default wing seeding every charter-seeding open runs.

use std::sync::Arc;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use persistence_kit::redact_postgres_secrets;

use super::INIT_NOW;

/// Idempotently seed the seven default wings for `handle`.
///
/// Reads existing `AI_Charter_Hint` drawers and skips wings that are already
/// present — safe to call on re-opens of an existing estate. Failure is
/// non-fatal: a warning is printed to stderr and the caller continues.
///
/// `estate_label` is a short description for the warning message (e.g. the
/// SQLite path, "in-memory", or "postgres") — it does not affect behaviour.
/// `connection_string` is the PostgreSQL connection string to scrub from the
/// warning, and `None` for the backends that have none.
pub(super) fn seed_wings_non_fatal(
    coord: &Arc<std::sync::Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    estate_label: &str,
    connection_string: Option<&str>,
) {
    // Epoch MILLISECONDS — the unit the store and HLC boundary consume
    // (`hlc.rs::send`, `sqlite.rs` timestamp codec). Supplying seconds here
    // backdates every seeded hint drawer to 1970 and corrupts audit ordering.
    let seed_now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(INIT_NOW);
    let seeded = match coord.lock() {
        Ok(mut coordinator) => coordinator
            .seed_default_wings(handle, seed_now)
            .map_err(|e| format!("{e:?}")),
        Err(poisoned) => Err(format!("coordinator lock poisoned: {poisoned}")),
    };
    if let Err(e) = seeded {
        let warning = format!(
            "aria-mcp: default wing seeding failed for {estate_label}: {e} — continuing"
        );
        let warning = match connection_string {
            Some(conn) => redact_postgres_secrets(&warning, conn),
            None => warning,
        };
        eprintln!("{warning}");
    }
}
