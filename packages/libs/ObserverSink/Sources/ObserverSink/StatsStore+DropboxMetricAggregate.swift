// StatsStore+DropboxMetricAggregate.swift
//
// StatsStore.DropboxMetricAggregate: per-dropbox metric row count and latest timestamp.

extension StatsStore {
    /// Per-dropbox metric aggregate: row count and latest timestamp.
    ///
    /// The manager dashboard shows `metricCount` and `lastMetricTs` per estate.
    /// Loading and decoding all rows does not scale to millions of rows, so this
    /// struct carries only the aggregate values, with no per-row tags or payloads.
    public struct DropboxMetricAggregate: Sendable {
        /// The dropbox identifier (estate UUID or app identifier).
        public let dropboxID: String
        /// Number of metric rows for this dropbox.
        public let metricCount: Int
        /// ISO-8601 UTC string of the most recent row, or nil when the dropbox has no rows.
        public let lastMetricTs: String?

        /// Creates an aggregate that carries the supplied values unchanged. The
        /// initializer does not compute `metricCount` or `lastMetricTs` from stored
        /// rows and does not check that the two values agree.
        public init(dropboxID: String, metricCount: Int, lastMetricTs: String?) {
            self.dropboxID = dropboxID
            self.metricCount = metricCount
            self.lastMetricTs = lastMetricTs
        }
    }
}
