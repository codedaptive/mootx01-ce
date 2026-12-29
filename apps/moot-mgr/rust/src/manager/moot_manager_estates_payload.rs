use std::collections::{BTreeMap, BTreeSet};

use crate::api_payloads::{EstatePayload, EstatesPayload};

use super::max_dropbox_ids_per_query::MAX_DROPBOX_IDS_PER_QUERY;
use super::{proxy_admin_estates, ManagerError, MootManager};

impl MootManager {
    /// Build the GET /api/estates payload: per-estate event rollups with queue
    /// stats, plus the admin section sourced by proxying the ARIA daemon's
    /// `GET /api/admin/estates` endpoint.
    ///
    /// The `admin` section is `None` here when the daemon is unreachable. When the
    /// daemon IS reachable, the daemon's hosted-estate list is decoded into `admin`
    /// so the console's Estates page shows the running daemon's estate. HttpReadApi
    /// replaces this field with the host's own EstateAdmin section; the two are not
    /// merged (see the note at the `aria_admin` assignment).
    pub fn estates_payload(&self) -> Result<EstatesPayload, ManagerError> {
        let store = self.require_store()?;
        let events = store.query_events(None)?;
        let mut counts: BTreeMap<String, i64> = BTreeMap::new();
        let mut last_ts: BTreeMap<String, f64> = BTreeMap::new();
        for e in &events {
            *counts.entry(e.estate.clone()).or_insert(0) += 1;
            let entry = last_ts.entry(e.estate.clone()).or_insert(f64::MIN);
            if e.ts_epoch > *entry {
                *entry = e.ts_epoch;
            }
        }

        // For each estate (dropbox) we only need the LATEST sample per metric name for the
        // eight queue and gate names (six queue.*, two locuskit.gate.*), not every
        // historical row. With millions of rows a `WHERE name IN (...)` still full-scans
        // those rows when the flooded names are these eight.
        // The query issues one indexed lookup per (name, dropboxID) pair and returns
        // ≤1 row per pair: 8 names × N dropboxes = at most 8N rows regardless of
        // table size, each seeking idx_metric_samples_dropbox_name_ts
        // (dropbox_id, name, ts) with ts DESC LIMIT 1.
        let queue_metric_names: BTreeSet<&str> = [
            "queue.depth",
            "queue.drain_count",
            "queue.idle_nonempty",
            "queue.latency_p50_ms",
            "queue.latency_p95_ms",
            "queue.head_of_line_age_s",
            "locuskit.gate.admit_count",
            "locuskit.gate.reject_count",
        ]
        .into_iter()
        .collect();
        // Restrict to the dropboxIDs seen in the event stream — the same
        // set of dropboxes that report queue metrics.
        let queue_dropbox_ids: Vec<&str> = events
            .iter()
            .map(|e| e.dropbox_id.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .take(MAX_DROPBOX_IDS_PER_QUERY)
            .collect();
        let queue_metric_name_slice: Vec<&str> = queue_metric_names.iter().copied().collect();
        let queue_metrics = store.query_latest_metrics_by_names_and_dropboxes(
            &queue_metric_name_slice,
            &queue_dropbox_ids,
        )?;
        // latest[(estate, metric)] = value of the newest sample.
        // The returned rows already hold ≤1 row per (name, dropboxID), but a single
        // dropbox may report metrics for multiple estates via tags["estate"]. Keep
        // the newest sample per (estate, metric) key, by ts_epoch.
        let mut latest: BTreeMap<(String, String), (f64, f64)> = BTreeMap::new(); // -> (value, ts)
        for m in queue_metrics.iter() {
            let est = m.tags.get("estate").cloned().unwrap_or_else(|| "unknown".to_string());
            let key = (est, m.name.clone());
            let entry = latest.entry(key).or_insert((m.value, m.ts_epoch));
            if m.ts_epoch > entry.1 {
                *entry = (m.value, m.ts_epoch);
            }
        }
        let latest_value = |estate: &str, metric: &str| {
            latest.get(&(estate.to_string(), metric.to_string())).map(|(v, _)| *v)
        };

        let rollups = counts
            .keys()
            .map(|id| {
                let has_queue = queue_metric_names
                    .iter()
                    .any(|n| latest_value(id, n).is_some());
                let queue = if has_queue {
                    Some(crate::api_payloads::QueueStats {
                        depth: latest_value(id, "queue.depth"),
                        drain_count: latest_value(id, "queue.drain_count"),
                        idle_nonempty: latest_value(id, "queue.idle_nonempty").map(|v| v > 0.0),
                        latency_p50_ms: latest_value(id, "queue.latency_p50_ms"),
                        latency_p95_ms: latest_value(id, "queue.latency_p95_ms"),
                        head_of_line_age_s: latest_value(id, "queue.head_of_line_age_s"),
                        gate_admit_count: latest_value(id, "locuskit.gate.admit_count"),
                        gate_reject_count: latest_value(id, "locuskit.gate.reject_count"),
                    })
                } else {
                    None
                };
                EstatePayload {
                    id: id.clone(),
                    event_count: *counts.get(id).unwrap_or(&0),
                    last_event_ts: last_ts
                        .get(id)
                        .filter(|t| **t > f64::MIN)
                        .map(|t| persistence_kit::timestamp::format_iso8601_epoch_seconds(*t)),
                    queue,
                }
            })
            .collect();

        // Proxy the daemon's admin/hosted-estate section. On any failure (daemon
        // down, decode error, timeout) admin is None. HttpReadApi unions these rows
        // with the local admin payload, taking whole daemon rows on UUID collisions
        // (ASCII case-insensitive) and retaining local-only rows.
        let aria_admin = proxy_admin_estates(self.daemon_base.as_deref());

        Ok(EstatesPayload {
            estates: rollups,
            admin: aria_admin,
        })
    }
}
