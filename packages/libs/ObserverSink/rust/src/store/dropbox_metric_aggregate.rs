//! `DropboxMetricAggregate`: one dropbox's metric row count and latest timestamp.

/// Per-dropbox metric aggregate: row count and latest timestamp.
///
/// Returned by `StatsStore::query_metric_aggregates_by_dropbox`. Carries only
/// the aggregate values, no per-row tags or payloads, so dashboard reads do not
/// load the dropbox's rows.
#[derive(Debug, Clone)]
pub struct DropboxMetricAggregate {
    /// The dropbox identifier (estate UUID or app identifier).
    pub dropbox_id: String,
    /// Number of metric rows for this dropbox (COUNT(*) WHERE dropbox_id = id).
    pub metric_count: usize,
    /// ISO-8601 UTC string of the most recent row, or None when count is 0.
    pub last_metric_ts: Option<String>,
}
