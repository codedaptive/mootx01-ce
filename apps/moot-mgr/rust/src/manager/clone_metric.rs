use observer_sink::MetricRow;

/// Clone a `MetricRow` (ObserverSink's MetricRow is not `Clone`, so reconstruct).
pub(super) fn clone_metric(m: &MetricRow) -> MetricRow {
    MetricRow {
        row_id: m.row_id,
        name: m.name.clone(),
        value: m.value,
        tags: m.tags.clone(),
        ts_epoch: m.ts_epoch,
        dropbox_id: m.dropbox_id.clone(),
    }
}
