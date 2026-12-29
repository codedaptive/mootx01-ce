use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Build the contradiction-sweep cycle for `handle`. Registration is reconciled
/// against the live `contradiction_sweep` preference before every tick. Each
/// fire runs one `propose_conflict_tunnels` pass under the resident's
/// embedding model ("minilm-v6"), a 50-row probe limit and a lexical top-k
/// of 10; the pass persists its tunnels itself and the closure returns only
/// the report.
pub fn build_contradiction_sweep_cycle(
    coord: &Arc<std::sync::Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: genius_locus_kit::EstateHandle,
) -> Option<
    Arc<
        dyn Fn() -> Result<
                genius_locus_kit::brain::conflict_projection_sweep::ConflictTunnelProposalReport,
                String,
            > + Send
            + Sync,
    >,
> {
    let sweep_coord = Arc::clone(coord);
    Some(Arc::new(move || {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        match sweep_coord.lock() {
            Ok(coord) => coord
                .propose_conflict_tunnels(&handle, "minilm-v6", 50, 10, now_ms)
                .map_err(|e| format!("{e:?}")),
            Err(e) => Err(format!("coordinator lock poisoned: {e}")),
        }
    }))
}
