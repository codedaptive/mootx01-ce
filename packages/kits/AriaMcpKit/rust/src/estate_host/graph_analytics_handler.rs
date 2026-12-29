use std::collections::BTreeSet;
use std::time::{Duration, UNIX_EPOCH};

use cognition_kit::{run_constellation, run_keystones};
use neuron_kit::autonomic_governor::GraphAnalyticsHandler;

// Recipe results are discarded: their structural telemetry is the effect of
// the scan. Keep the same Keystones depth as the Swift host.
const GRAPH_ANALYTICS_TOP_K: usize = 100;

/// Build the per-wing Keystones and Constellation structural telemetry scan.
///
/// Resolve live wings under one coordinator lock, then lock separately for each
/// wing's recipes so other coordinator users can run between phases and wings.
/// Use the governor's injected tick instant, not a daemon clock read, as required
/// by ARIA_MCP_SPEC §11.1 and NEURONKIT_SPEC's handler clock contract.
/// The handler runs synchronously on the governor thread: a long scan delays
/// that tick and stop, which joins the governor thread.
pub(super) fn graph_analytics_handler() -> GraphAnalyticsHandler {
    Box::new(|coordinator, handle, now| {
        let ts = now
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs_f64();
        let wings: BTreeSet<String> = {
            let guard = coordinator
                .lock()
                .map_err(|e| format!("coordinator lock poisoned: {e}"))?;
            let drawers = guard.all_drawers(handle).map_err(|e| format!("{e:?}"))?;
            let ids: Vec<String> = drawers
                .into_iter()
                .filter(|drawer| drawer.tombstoned_at.is_none())
                .map(|drawer| drawer.parent_node_id)
                .collect();
            let names = guard
                .try_resolve_drawer_node_names(handle, &ids)
                .map_err(|e| format!("{e:?}"))?;
            ids.iter()
                .filter_map(|id| names.get(id).map(|(wing, _)| wing.clone()))
                .collect()
        };
        for wing in wings {
            let guard = coordinator
                .lock()
                .map_err(|e| format!("coordinator lock poisoned: {e}"))?;
            run_keystones(&guard, handle, &wing, GRAPH_ANALYTICS_TOP_K, ts)
                .map_err(|e| format!("{e:?}"))?;
            run_constellation(&guard, handle, &wing, ts).map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    })
}
