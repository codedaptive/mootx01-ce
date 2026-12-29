use std::collections::{BTreeMap, BTreeSet};

use observer_sink::{DropboxMetricAggregate, EventRow};

use crate::status_report::{GroupCount, StatusReport};

use super::tail_reversed::tail_reversed;
use super::{ManagerError, MootManager};

impl MootManager {
    // MARK: - Read / status surface (CLI)

    /// Build a `StatusReport` summarising the store's current contents, grouped
    /// BY DROPBOX and BY ESTATE.
    pub fn status(
        &self,
        now_epoch: f64,
        recent_event_limit: usize,
    ) -> Result<StatusReport, ManagerError> {
        let store = self.require_store()?;
        let monitoring_enabled = store.is_monitoring_enabled()?;
        // The metric total is a single SQL COUNT(*), via count_metrics(). Event rows
        // are read in full (`query_events(None)`) to derive the dropbox and estate
        // sets. Per-dropbox metric counts come from query_metric_aggregates_by_dropbox,
        // driven by those event dropbox IDs (every metric-emitting dropbox also emits
        // events).
        let total_metrics = store.count_metrics()? as i64;
        let events = store.query_events(None)?;

        // Derive the set of known dropbox IDs from the (cheap) event rows.
        let event_dropbox_ids: Vec<String> = {
            let mut ids: BTreeSet<String> = BTreeSet::new();
            for e in &events {
                ids.insert(e.dropbox_id.clone());
            }
            ids.into_iter().collect()
        };
        let event_dropbox_id_strs: Vec<&str> = event_dropbox_ids.iter().map(String::as_str).collect();
        let metric_aggregates: Vec<DropboxMetricAggregate> =
            store.query_metric_aggregates_by_dropbox(&event_dropbox_id_strs)?;
        let mut dropbox_metric_counts: BTreeMap<String, i64> = metric_aggregates
            .into_iter()
            .map(|a| (a.dropbox_id, a.metric_count as i64))
            .collect();

        // By-dropbox: count metrics and events per dropbox id.
        let mut dropbox_events: BTreeMap<String, i64> = BTreeMap::new();
        for e in &events {
            *dropbox_events.entry(e.dropbox_id.clone()).or_insert(0) += 1;
        }
        let mut dropbox_keys: BTreeSet<String> = BTreeSet::new();
        dropbox_keys.extend(dropbox_metric_counts.keys().cloned());
        dropbox_keys.extend(dropbox_events.keys().cloned());
        let by_dropbox: Vec<GroupCount> = dropbox_keys
            .iter()
            .map(|key| GroupCount {
                key: key.clone(),
                metric_count: dropbox_metric_counts.remove(key).unwrap_or(0),
                event_count: *dropbox_events.get(key).unwrap_or(&0),
            })
            .collect();

        // By-estate: counts event rows only. Metric rows are not counted here, even
        // when their tags name an estate.
        let mut estate_events: BTreeMap<String, i64> = BTreeMap::new();
        for e in &events {
            *estate_events.entry(e.estate.clone()).or_insert(0) += 1;
        }
        let by_estate: Vec<GroupCount> = estate_events
            .iter()
            .map(|(key, count)| GroupCount {
                key: key.clone(),
                metric_count: 0,
                event_count: *count,
            })
            .collect();

        // Recent events: query_events returns oldest-first; take the newest tail
        // and reverse so the report is newest-first.
        let recent_events = tail_reversed(events, recent_event_limit);
        let store_health = store.storage_stats(now_epoch as i64)?;

        Ok(StatusReport {
            monitoring_enabled,
            total_metrics,
            total_events: recent_total_events(&recent_events, &by_estate),
            by_dropbox,
            by_estate,
            recent_events,
            store_health,
        })
    }
}

/// The status report's `total_events` is the full event count. `tail_reversed`
/// already truncated to the recent window, so recompute the full total from the
/// by-estate breakdown (which counts ALL events, pre-truncation).
fn recent_total_events(_recent: &[EventRow], by_estate: &[GroupCount]) -> i64 {
    by_estate.iter().map(|g| g.event_count).sum()
}
