use std::collections::BTreeMap;

use observer_sink::MetricRow;

use crate::manager::clone_metric::clone_metric;

/// One VizGraph sample group: (estate, signal name).
type SignalKey = (String, String);

/// Group the viz samples by (estate, signal): the latest sample of each key and
/// each key's sample count, honouring the optional estate filter.
pub(super) fn latest_viz_samples(
    viz_metrics: &[MetricRow],
    estate: Option<&str>,
) -> (BTreeMap<SignalKey, MetricRow>, BTreeMap<SignalKey, i64>) {
    let mut latest: BTreeMap<SignalKey, MetricRow> = BTreeMap::new();
    let mut sample_counts: BTreeMap<SignalKey, i64> = BTreeMap::new();
    for m in viz_metrics {
        let est = m.tags.get("estate").cloned().unwrap_or_else(|| "unknown".to_string());
        // Honour the optional estate filter against the sample's estate tag.
        if let Some(filter) = estate {
            if !filter.is_empty() && filter != "all" && est != filter {
                continue;
            }
        }
        let key = (est, m.name.clone());
        *sample_counts.entry(key.clone()).or_insert(0) += 1;
        match latest.get(&key) {
            Some(prev) if m.ts_epoch <= prev.ts_epoch => {}
            _ => {
                latest.insert(key, clone_metric(m));
            }
        }
    }
    (latest, sample_counts)
}
