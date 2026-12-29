use std::collections::BTreeMap;

use observer_sink::MetricRow;

use crate::api_payloads::GraphAnalyticPayload;

/// Analytic overlay rows, sorted (estate, signal) for byte-stable output.
pub(super) fn graph_analytics(
    latest: &BTreeMap<(String, String), MetricRow>,
    sample_counts: &BTreeMap<(String, String), i64>,
) -> Vec<GraphAnalyticPayload> {
    let mut analytic_keys: Vec<&(String, String)> = latest.keys().collect();
    analytic_keys.sort();
    analytic_keys
        .iter()
        .map(|key| {
            let row = &latest[*key];
            GraphAnalyticPayload {
                estate: key.0.clone(),
                signal: key.1.clone(),
                value: row.value,
                ts: persistence_kit::timestamp::format_iso8601_epoch_seconds(row.ts_epoch),
                sample_count: *sample_counts.get(*key).unwrap_or(&0),
            }
        })
        .collect()
}
