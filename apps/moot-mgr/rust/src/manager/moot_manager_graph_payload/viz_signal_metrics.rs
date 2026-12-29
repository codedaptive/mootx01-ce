use std::collections::BTreeSet;

use observer_sink::{MetricRow, StatsStore};

use crate::manager::max_dropbox_ids_per_query::MAX_DROPBOX_IDS_PER_QUERY;
use crate::manager::ManagerError;

/// Per-dropbox row cap for the viz-metric historical scan. The graph path
/// dedups to latest-per-(estate,signal), so the newest N rows suffice.
const MAX_METRIC_ROWS_PER_DROPBOX: usize = 2000;

/// Read the VizGraph signal samples from the stats store, per event dropboxID.
pub(super) fn viz_signal_metrics(store: &StatsStore) -> Result<Vec<MetricRow>, ManagerError> {
    // The five canonical VizGraph signal names — the wire contract between
    // the SubstrateML emitter and this reader (kept inline so the host takes
    // no dependency on the analytics layer just to recognise its names).
    let viz_signals: BTreeSet<&str> = [
        "community.assignment",
        "centrality.score",
        "nmf.factor",
        "anomaly.flag",
        "edge.decayed_weight",
    ]
    .into_iter()
    .collect();
    // VizGraph signal metrics: filter by event dropboxIDs to prevent a full
    // metric_samples table scan when millions of unrelated rows are present.
    // Unlike queue metrics (one dropbox per estate), VizGraph signals from
    // SubstrateML may be emitted by a single dropboxID for multiple estates —
    // the estate is carried as a row tag, not encoded in the dropboxID.  So
    // query_metrics_by_names per dropboxID is used (not query_latest_metrics_
    // by_names_and_dropboxes) to ensure rows for ALL estates within a dropboxID
    // are returned; `latest_viz_samples` keeps the latest per (estate, signal).
    let viz_events = store.query_events(None)?;
    let viz_dropbox_ids: Vec<String> = viz_events
        .iter()
        .map(|e| e.dropbox_id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .take(MAX_DROPBOX_IDS_PER_QUERY)
        .collect();
    let viz_signal_slice: Vec<&str> = viz_signals.iter().copied().collect();
    let mut viz_metrics: Vec<MetricRow> = Vec::new();
    for dropbox_id in &viz_dropbox_ids {
        let rows = store.query_metrics_by_names(&viz_signal_slice, Some(dropbox_id.as_str()), Some(MAX_METRIC_ROWS_PER_DROPBOX))?;
        viz_metrics.extend(rows);
    }
    Ok(viz_metrics)
}
