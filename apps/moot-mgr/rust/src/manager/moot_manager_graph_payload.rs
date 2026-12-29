mod compact_edges;
mod compact_node_arrays;
mod compact_nodes;
mod fallback_communities;
#[cfg(test)]
mod fallback_communities_tests;
mod graph_analytics;
mod latest_viz_samples;
mod read_topology_snapshot;
mod topology_read;
mod topology_read_default;
mod viz_signal_metrics;

use crate::api_payloads::GraphPayload;

use super::encode_q16_base64::encode_q16_base64;
use super::{ManagerError, MootManager};

use compact_edges::compact_edges;
use compact_nodes::compact_nodes;
use fallback_communities::fallback_communities;
use graph_analytics::graph_analytics;
use latest_viz_samples::latest_viz_samples;
use read_topology_snapshot::read_topology_snapshot;
use viz_signal_metrics::viz_signal_metrics;

impl MootManager {
    /// Build the full GET /api/graph payload (`level` absent or `full`): the Topology node-link snapshot.
    ///
    /// Structure (nodes/edges) is read from the shared stats store's
    /// `topology_snapshots` table (the autonomic governor writes a row per estate
    /// on its cadence). When no snapshot is available yet, `structure_pending` is
    /// true with an honest enumeration. Analytics are sourced locally from the
    /// VizGraph signal samples; communities prefer the snapshot's governor
    /// descriptors enriched via `enrich_communities` (community enrichment), keeping the
    /// count-only local rollup when the snapshot predates the communities field.
    pub fn graph_payload(
        &self,
        now_epoch: f64,
        estate: Option<&str>,
    ) -> Result<GraphPayload, ManagerError> {
        let store = self.require_store()?;

        let viz_metrics = viz_signal_metrics(store)?;
        let (latest, sample_counts) = latest_viz_samples(&viz_metrics, estate);
        let analytics = graph_analytics(&latest, &sample_counts);
        let fallback = fallback_communities(&latest);

        let topology = read_topology_snapshot(store, estate, self.fdc.as_ref())?;
        let total_node_count = topology.nodes.len();
        let total_edge_count = topology.edges.len();

        // Build the compact parallel-array wire payload from the stored per-object nodes/edges.
        //
        // Parallel node arrays eliminate per-node JSON key overhead.
        // Compact edges `[si, ti, w, et]` eliminate UUID duplication in edge endpoints
        // (70k edges × 2 × 36-char UUIDs ≈ 5 MB saved).
        let nodes = compact_nodes(&topology.nodes);
        let (edges, edge_time_origin) = compact_edges(&topology.edges, &nodes.id_to_idx);

        Ok(GraphPayload {
            ids: nodes.ids,
            community_id: nodes.community_id,
            centrality: nodes.centrality,
            anomaly: nodes.anomaly,
            created_ts: nodes.created_ts,
            tombstoned: nodes.tombstoned,
            codes: nodes.codes,
            code_index: nodes.code_index,
            position_q16: encode_q16_base64(&nodes.positions),
            representatives: nodes.representatives,
            edges,
            edge_time_origin,
            communities: topology.communities.unwrap_or(fallback),
            folds: topology.folds,
            bridges: topology.bridges,
            topology_version: topology.topology_version,
            coordinate_frame_version: topology.coordinate_frame_version,
            view_level: "full".to_string(),
            focus_key: None,
            activity_ids: Vec::new(),
            activity_keys: Vec::new(),
            total_node_count,
            total_edge_count,
            lod_truncated: false,
            analytics,
            structure_pending: topology.structure_pending,
            pending: topology.pending,
            generated_ts: topology.generated_ts,
            estate: estate
                .filter(|e| !e.is_empty())
                .map(|e| e.to_string())
                .unwrap_or_else(|| "all".to_string()),
            snapshot_ts: persistence_kit::timestamp::format_iso8601_epoch_seconds(now_epoch),
        })
    }
}
