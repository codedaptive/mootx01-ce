use std::collections::{BTreeMap, BTreeSet};

use observer_sink::{DropboxMetricAggregate, EventRow};

use crate::api_payloads::DropboxSummaryPayload;

/// Build per-dropbox summary payloads from aggregate query results.
///
/// Takes pre-computed metric aggregates (count + last_ts from SQL) and raw
/// event rows, so no full metric_samples table scan is needed. The aggregate
/// queries issue O(|dropboxes|) targeted SQL calls instead of decoding every
/// metric row in the store.
pub(super) fn build_dropbox_summaries_from_aggregates(
    metric_aggregates: &[DropboxMetricAggregate],
    events: &[EventRow],
) -> Vec<DropboxSummaryPayload> {
    let mut metric_counts: BTreeMap<String, i64> = BTreeMap::new();
    let mut last_metric_ts_iso: BTreeMap<String, String> = BTreeMap::new();
    for agg in metric_aggregates {
        metric_counts.insert(agg.dropbox_id.clone(), agg.metric_count as i64);
        if let Some(ref ts) = agg.last_metric_ts {
            last_metric_ts_iso.insert(agg.dropbox_id.clone(), ts.clone());
        }
    }
    let mut event_counts: BTreeMap<String, i64> = BTreeMap::new();
    let mut last_event_ts: BTreeMap<String, f64> = BTreeMap::new();
    for ev in events {
        *event_counts.entry(ev.dropbox_id.clone()).or_insert(0) += 1;
        let e = last_event_ts.entry(ev.dropbox_id.clone()).or_insert(f64::MIN);
        if ev.ts_epoch > *e {
            *e = ev.ts_epoch;
        }
    }
    let mut ids: BTreeSet<String> = BTreeSet::new();
    ids.extend(metric_counts.keys().cloned());
    ids.extend(event_counts.keys().cloned());
    ids.into_iter()
        .map(|id| {
            // last_seen is the later of the most-recent metric and most-recent event.
            let lm_iso = last_metric_ts_iso.get(&id).cloned();
            let le = last_event_ts.get(&id).copied().filter(|t| *t > f64::MIN);
            let last_seen_iso = match (lm_iso, le) {
                (Some(m_iso), Some(e_epoch)) => {
                    // Compare via ISO-8601 string lexicographic order (UTC, same format).
                    let e_iso = persistence_kit::timestamp::format_iso8601_epoch_seconds(e_epoch);
                    Some(if m_iso >= e_iso { m_iso } else { e_iso })
                }
                (Some(m_iso), None) => Some(m_iso),
                (None, Some(e_epoch)) => Some(persistence_kit::timestamp::format_iso8601_epoch_seconds(e_epoch)),
                (None, None) => None,
            };
            DropboxSummaryPayload {
                name: id.clone(),
                metric_count: *metric_counts.get(&id).unwrap_or(&0),
                event_count: *event_counts.get(&id).unwrap_or(&0),
                last_seen_iso,
            }
        })
        .collect()
}
