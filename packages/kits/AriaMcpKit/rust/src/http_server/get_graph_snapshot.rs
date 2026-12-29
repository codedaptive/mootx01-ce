//! [`get_graph_snapshot`]: the GET /api/graph route.

use super::topology_snapshot_key::topology_snapshot_key;
use observer_sink::StatsStore;

/// GET /api/graph — serve the pre-computed topology snapshot from the stats store.
///
/// The autonomic governor recomputes topology on its own cadence (default 5 min)
/// and writes the payload to `stats_store.write_topology_snapshot`. This layer
/// reads from `topology_snapshots` via `latest_topology_snapshot` and returns
/// the stored bytes verbatim. There is NO compute-on-read fallback — the governor
/// is the single source of topology truth.
///
/// When `stats_store` is None (no store configured) or `latest_topology_snapshot`
/// returns None (governor has not fired yet), responds with `structurePending: true`.
///
/// Estate ID is the default estate's UUID string. The `?estate=` query param is
/// not parsed; this endpoint always reads the registry default estate. The registry
/// supports additional estates, but this endpoint does not resolve them.
pub(super) fn get_graph_snapshot(
    registry: &crate::estate_registry::EstateRegistry,
    stats_store: Option<&StatsStore>,
) -> (u16, Vec<u8>) {
    const PENDING: &[u8] = br#"{"nodes":[],"edges":[],"structurePending":true,"communities":[]}"#;

    let store = match stats_store {
        Some(s) => s,
        None => return (200, PENDING.to_vec()),
    };

    // The snapshot key is the uppercase hyphenated estate id: the contract, what the Swift
    // governor writes and what Swift reads (`uuidString`); `Uuid::to_string` alone is
    // lowercase. The Rust governor writes under this key too, so either host's snapshot
    // is found here.
    let estate_id = topology_snapshot_key(registry.default.handle.estate_uuid);
    match store.latest_topology_snapshot(Some(&estate_id)) {
        Ok(Some(payload)) => (200, payload.into_bytes()),
        Ok(None) => (200, PENDING.to_vec()),
        Err(e) => {
            eprintln!("aria-mcp: GET /api/graph snapshot read failed: {e:?}");
            (200, PENDING.to_vec())
        }
    }
}
