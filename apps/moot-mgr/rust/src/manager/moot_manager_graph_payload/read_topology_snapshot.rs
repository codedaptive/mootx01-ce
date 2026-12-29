use observer_sink::StatsStore;

use crate::api_payloads::StoredGraphPayload;
use crate::manager::{FdcFacts, ManagerError, MootManager};

use super::topology_read::TopologyRead;

/// Read the topology snapshot from the shared stats store. A missing,
/// undecodable or still-pending snapshot yields `TopologyRead::default()`.
pub(super) fn read_topology_snapshot(
    store: &StatsStore,
    estate: Option<&str>,
    fdc: &dyn FdcFacts,
) -> Result<TopologyRead, ManagerError> {
    // "all"/empty/None → newest snapshot across all estates; an explicit
    // estate filter reads that estate's row.
    let estate_key: Option<&str> = match estate {
        Some(e) if !e.is_empty() && e != "all" => Some(e),
        _ => None,
    };
    if let Some(snapshot) = store.latest_topology_snapshot(estate_key)? {
        if let Ok(stored) = serde_json::from_str::<StoredGraphPayload>(&snapshot) {
            if !stored.structure_pending {
                return Ok(TopologyRead {
                    // Prefer the governor's real community
                    // descriptors, enriched with FDC labels (dominantUdcCode
                    // passed through as `code` — it drives the digit-derived
                    // community color). Keep the local count-only rollup when
                    // the snapshot predates the communities field.
                    communities: stored
                        .communities
                        .as_ref()
                        .map(|raw| MootManager::enrich_communities(raw, fdc)),
                    folds: MootManager::enrich_folds(&stored.folds, fdc),
                    nodes: stored.nodes,
                    edges: stored.edges,
                    bridges: stored.bridges,
                    topology_version: stored.topology_version.unwrap_or(2),
                    coordinate_frame_version: stored.coordinate_frame_version.unwrap_or(0),
                    structure_pending: false,
                    generated_ts: stored.generated_ts,
                    pending: Vec::new(),
                });
            }
        }
    }
    Ok(TopologyRead::default())
}
