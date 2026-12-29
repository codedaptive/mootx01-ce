// autonomic_governor/graph_centrality_duty.rs
//
// The `graph_centrality_duty` function.

use std::sync::{Arc, Mutex};
use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::GRAPH_CENTRALITY_SCAN_NODE_CAP;

// ── Graph-centrality producer duty ──────────────────────────────────────────────

/// Compute per-drawer eigenvalue centrality for the whole estate and register it
/// as a `GraphCache`, taking the `unionBest` / `matrixAware` recall `graph` score
/// column from dark to live.
///
/// It reads the estate structure graph (drawers + tunnels + kg_facts) through the
/// coordinator, shapes it into the (node_ids, edges) the `neuron_kit::keystones`
/// oracle consumes, runs that oracle over ALL drawers
/// (`top_k = node count`), and installs the per-drawer scores on the coordinator.
///
/// Math ownership (I-17): owns NO math. Eigenvalue centrality is the
/// conformance-gated SubstrateML primitive surfaced by `neuron_kit::keystones`;
/// this duty only shapes the graph and caches the scores. A faithful cadence
/// wrapper of a direct `keystones` call on the same graph.
///
/// Determinism: no clock read — the registration is a pure function of the estate
/// state. The only side effect is the cache registration (idempotent
/// re-registration replaces the prior snapshot). An empty estate registers an
/// empty cache (every `graph_score` 0.0 — correct, C-16).
///
/// Locking: takes the coordinator `Mutex` briefly — three reads + one register.
/// Returns the lock-poison or read error as a string for the caller to log; the
/// governor loop continues on error (never crashes the daemon).
pub(super) fn graph_centrality_duty(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    estate_id: &str,
    now_epoch_secs: f64,
) -> Result<(), String> {
    use crate::graph_centrality::{
        build_centrality_graph, compute_centrality_scores, GraphCentralityCache,
    };

    let mut coord = coord
        .lock()
        .map_err(|e| format!("coordinator lock poisoned: {e}"))?;

    let all_drawers = coord
        .all_drawers(handle)
        .map_err(|e| format!("all_drawers failed: {e:?}"))?;
    let tunnels = coord
        .all_tunnels(handle)
        .map_err(|e| format!("all_tunnels failed: {e:?}"))?;
    let facts = coord
        .recall_kg_facts_background(handle)
        .map_err(|e| format!("recall_kg_facts_background failed: {e:?}"))?;

    // Cap to GRAPH_CENTRALITY_SCAN_NODE_CAP live drawers. Drawers beyond the cap
    // score 0.0 (spec C-16). Sort by id first so the capped subset is deterministic.
    let mut live_drawers: Vec<_> = all_drawers
        .iter()
        .filter(|d| d.tombstoned_at.is_none())
        .cloned()
        .collect();
    live_drawers.sort_by(|a, b| a.id.cmp(&b.id));
    if live_drawers.len() > GRAPH_CENTRALITY_SCAN_NODE_CAP {
        eprintln!(
            "AutonomicGovernor: graph-centrality scan: {} live drawers exceeds cap {}; \
             scoring first {}",
            live_drawers.len(),
            GRAPH_CENTRALITY_SCAN_NODE_CAP,
            GRAPH_CENTRALITY_SCAN_NODE_CAP
        );
        live_drawers.truncate(GRAPH_CENTRALITY_SCAN_NODE_CAP);
    }

    let graph = build_centrality_graph(&live_drawers, &tunnels, &facts);
    // estate_id and now_epoch_secs tag the VizGraph telemetry.
    let scores = compute_centrality_scores(&graph, estate_id, now_epoch_secs);

    coord.register_graph_cache(handle, Arc::new(GraphCentralityCache::new(scores)));
    Ok(())
}
