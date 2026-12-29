// `GroupCount`: one group's sample counts in a `StatusReport`.

/// Sample counts attributed to one group key (a dropbox id or an estate id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupCount {
    /// The group key — a dropbox id (by-dropbox) or an estate id (by-estate).
    pub key: String,
    /// Number of metric samples attributed to this group.
    pub metric_count: i64,
    /// Number of event samples attributed to this group.
    pub event_count: i64,
}
