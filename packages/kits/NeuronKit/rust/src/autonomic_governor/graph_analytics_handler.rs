// autonomic_governor/graph_analytics_handler.rs
//
// The `GraphAnalyticsHandler` type alias.

use std::sync::{Arc, Mutex};
use std::time::SystemTime;
use genius_locus_kit::{EstateCoordinator, EstateHandle};

// ── AutonomicGovernor ─────────────────────────────────────────────────────────

/// Host-injected graph-analytics handler, called synchronously on the governor
/// thread with the shared coordinator, estate handle, and tick's injected `now`.
/// No coordinator lock is held; the handler must lock the coordinator itself
/// (per wing or once). Errors are logged and do not reach the tick report.
pub type GraphAnalyticsHandler = Box<
    dyn FnMut(&Arc<Mutex<EstateCoordinator>>, &EstateHandle, SystemTime) -> Result<(), String> + Send,
>;
