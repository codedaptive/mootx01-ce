// status_report.rs — data model for the CLI `status` subcommand.
//
// The summary groups samples BY DROPBOX and BY ESTATE rather than collapsing to a
// single global figure; headline totals are kept too, but the per-group
// breakdowns are the primary view.

use observer_sink::EventRow;
use persistence_kit::StorageStats;

// `GroupCount` and the text rendering are their own files; `StatusReport` stays here.
mod group_count;
mod status_report_render_text;

pub use group_count::GroupCount;

/// A point-in-time summary of the manager's stats store. Built by
/// `MootManager::status`.
pub struct StatusReport {
    /// Whether monitoring is currently enabled (the global on/off switch).
    pub monitoring_enabled: bool,
    /// Total metric samples in the store across all dropboxes.
    pub total_metrics: i64,
    /// Total event samples in the store across all dropboxes.
    pub total_events: i64,
    /// Per-dropbox sample breakdown, sorted by key for stable output.
    pub by_dropbox: Vec<GroupCount>,
    /// Per-estate event breakdown, sorted by key. Counts event rows only. Metric
    /// rows are not counted here, even when their tags name an estate.
    pub by_estate: Vec<GroupCount>,
    /// The most-recent events (newest first), up to the caller's limit.
    pub recent_events: Vec<EventRow>,
    /// DB-layer health of the manager's own stats store, or `None` if the
    /// backend does not support introspection.
    pub store_health: Option<StorageStats>,
}
