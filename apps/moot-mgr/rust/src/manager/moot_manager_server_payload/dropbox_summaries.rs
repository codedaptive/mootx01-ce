use std::collections::BTreeSet;

use observer_sink::{DropboxMetricAggregate, EventRow, StatsStore};

use crate::api_payloads::DropboxSummaryPayload;
use crate::manager::build_dropbox_summaries_from_aggregates::build_dropbox_summaries_from_aggregates;
use crate::manager::ManagerError;

/// Per-dropbox summaries (Connects tab / Overview observers panel).
/// Drive the dropbox ID list from events (cheap); then fetch per-dropbox
/// metric aggregate (count + last ts) with a targeted SQL query, avoiding
/// a full metric_samples table scan for large stores.
pub(super) fn dropbox_summaries(
    store: &StatsStore,
    events: &[EventRow],
) -> Result<Vec<DropboxSummaryPayload>, ManagerError> {
    let payload_dropbox_ids: Vec<String> = {
        let mut ids: BTreeSet<String> = BTreeSet::new();
        for e in events {
            ids.insert(e.dropbox_id.clone());
        }
        ids.into_iter().collect()
    };
    let payload_dropbox_id_strs: Vec<&str> = payload_dropbox_ids.iter().map(String::as_str).collect();
    let metric_aggregates: Vec<DropboxMetricAggregate> =
        store.query_metric_aggregates_by_dropbox(&payload_dropbox_id_strs)?;
    Ok(build_dropbox_summaries_from_aggregates(&metric_aggregates, events))
}
