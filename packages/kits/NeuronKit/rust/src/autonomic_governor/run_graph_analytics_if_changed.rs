// autonomic_governor/run_graph_analytics_if_changed.rs
//
// The `run_graph_analytics_if_changed` function.

use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::GraphAnalyticsHandler;

pub(super) fn run_graph_analytics_if_changed(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    handler: &mut GraphAnalyticsHandler,
    last_signature: &mut Option<String>,
    signature: String,
    now: SystemTime,
) {
    if last_signature.as_deref() == Some(signature.as_str()) {
        return;
    }
    *last_signature = Some(signature);
    if let Err(e) = handler(coord, handle, now) {
        eprintln!("AutonomicGovernor: graph analytics error: {e}");
    }
}
