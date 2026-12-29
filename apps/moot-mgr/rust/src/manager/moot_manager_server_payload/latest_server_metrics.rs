use std::collections::BTreeMap;

use observer_sink::{MetricRow, StatsStore};

use crate::manager::clone_metric::clone_metric;
use crate::manager::ManagerError;

/// Read the server metrics and keep the latest and second-latest sample per
/// metric name: `map[name] = (newer, older)`, where `older` is `None` until a
/// second sample exists.
pub(super) fn latest_server_metrics(
    store: &StatsStore,
) -> Result<BTreeMap<String, (MetricRow, Option<MetricRow>)>, ManagerError> {
    // Name-filtered query: the name set is fixed (6 names). Filtering in SQL,
    // rather than filtering every metric row in memory, keeps other metric names out
    // of the server section, so a noisy producer cannot flood arbitrary names into
    // it. The row count is not capped; it is bounded only by retention.
    let server_metric_names: &[&str] = &[
        "server.rss_mb",
        "server.cpu_user_ms",
        "server.rpc_count",
        "server.connections",
        "server.proto_version",
        "substrate.kernel.backend_selected",
    ];
    let server_metrics = store.query_metrics_by_names(server_metric_names, None, None)?;
    // latest_by_name[name] = (newer, older). older is None until the second sample.
    let mut latest_by_name: BTreeMap<String, (MetricRow, Option<MetricRow>)> = BTreeMap::new();
    for m in server_metrics.iter() {
        match latest_by_name.get(&m.name) {
            Some((prev, _)) if m.ts_epoch > prev.ts_epoch => {
                let prev_clone = clone_metric(prev);
                latest_by_name.insert(m.name.clone(), (clone_metric(m), Some(prev_clone)));
            }
            Some((prev, second)) => {
                let newer_than_second =
                    second.as_ref().map(|s| m.ts_epoch > s.ts_epoch).unwrap_or(true);
                if newer_than_second {
                    let prev_clone = clone_metric(prev);
                    latest_by_name.insert(m.name.clone(), (prev_clone, Some(clone_metric(m))));
                }
            }
            None => {
                latest_by_name.insert(m.name.clone(), (clone_metric(m), None));
            }
        }
    }
    Ok(latest_by_name)
}
