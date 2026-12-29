use super::StatsStore;

impl StatsStore {
    /// Current ObserverSink schema version.
    pub const SCHEMA_VERSION: i32 = 7;

    /// Row cap for bounded named metric queries.
    pub const MAX_METRIC_ROWS_PER_NAMED_QUERY: usize = 8192;

    /// Reason returned when an operation requires an open store.
    pub const NOT_OPEN_REASON: &'static str =
        "StatsStore is not open: call open() before any read or write; a closed store cannot be reopened";
}
