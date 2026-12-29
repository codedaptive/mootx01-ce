mod capability_names;
mod dropbox_summaries;
mod latest_server_metrics;
mod server_count;
#[cfg(test)]
mod server_count_tests;
mod server_rates;

use std::collections::BTreeSet;

use crate::api_payloads::ServerPayload;

use self::capability_names::capability_names;
use self::dropbox_summaries::dropbox_summaries;
use self::latest_server_metrics::latest_server_metrics;
use self::server_count::server_count;
use self::server_rates::server_rates;
use super::{ManagerError, MootManager};

impl MootManager {
    // MARK: - HTTP read-API payload builders
    //
    // These project the store's current contents into the GUI wire shapes. All
    // are metadata-only — the content-safety invariant is enforced here at the
    // boundary: nothing that could carry rung/memory content is read or projected.

    /// Build the GET /api/server payload. Server.* metric fields are read from
    /// the latest matching samples; all default to `None` when no samples exist
    /// (the dashboard renders n/a chips rather than fabricating values).
    pub fn server_payload(
        &self,
        now_epoch: f64,
        uptime_seconds: i64,
    ) -> Result<ServerPayload, ManagerError> {
        let store = self.require_store()?;
        let monitoring_enabled = store.is_monitoring_enabled()?;
        // The metric total is a single SQL COUNT(*). Per-dropbox metric summaries come
        // from query_metric_aggregates_by_dropbox. Event rows are read in full
        // (`query_events(None)`) to count estates, so that read is not an aggregate.
        // Per-name server metrics use the targeted name-filtered query.
        let total_metrics = store.count_metrics()? as i64;
        let events = store.query_events(None)?;
        let estate_count = events
            .iter()
            .map(|e| e.estate.clone())
            .collect::<BTreeSet<_>>()
            .len() as i64;
        let health = store.storage_stats(now_epoch as i64)?;

        let latest_by_name = latest_server_metrics(store)?;
        let latest_value = |name: &str| latest_by_name.get(name).map(|(n, _)| n.value);
        let rss_mb = latest_value("server.rss_mb");
        let cpu_user_ms = latest_value("server.cpu_user_ms");
        let rpc_count = latest_value("server.rpc_count").map(server_count);
        let connections = latest_value("server.connections").map(server_count);
        let proto_version = latest_by_name
            .get("server.proto_version")
            .and_then(|(n, _)| n.tags.get("version").cloned());
        let kernel_backend = latest_by_name
            .get("substrate.kernel.backend_selected")
            .and_then(|(n, _)| n.tags.get("backend").cloned());
        let (rpc_rate, cpu_pct) = server_rates(&latest_by_name);

        let by_dropbox = dropbox_summaries(store, &events)?;

        Ok(ServerPayload {
            monitoring_enabled,
            uptime_seconds,
            estate_count,
            total_metrics,
            total_events: events.len() as i64,
            store_size_bytes: health.as_ref().map(|h| h.logical_size_bytes).unwrap_or(0),
            store_page_count: health.as_ref().and_then(|h| h.page_count),
            store_freelist_page_count: health.as_ref().and_then(|h| h.freelist_page_count),
            store_wal_frame_count: health.as_ref().and_then(|h| h.wal_frame_count),
            store_cache_hit_ratio: health.as_ref().and_then(|h| h.cache_hit_ratio),
            store_transaction_commit_count: health.as_ref().and_then(|h| h.transaction_commit_count),
            store_row_count: health.as_ref().and_then(|h| h.row_count.map(|r| r as i64)),
            rss_mb,
            cpu_user_ms,
            rpc_count,
            connections,
            proto_version,
            kernel_backend,
            rpc_rate,
            cpu_pct,
            by_dropbox,
            capabilities: capability_names(),
        })
    }
}
