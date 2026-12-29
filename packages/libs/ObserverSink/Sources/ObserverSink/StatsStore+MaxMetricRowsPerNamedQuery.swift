// StatsStore+MaxMetricRowsPerNamedQuery.swift
//
// StatsStore.maxMetricRowsPerNamedQuery: the row cap on bounded queryMetricsByNames calls.

extension StatsStore {
    /// Hard cap on the row count of any bounded `queryMetricsByNames` call.
    ///
    /// A supplied `limit` larger than this is clamped, so no single named-set
    /// query can materialize more than this many rows even if a caller passes
    /// an oversized (or attacker-influenced) limit. The value is justified by
    /// legitimate production rates, not picked round: the perf-health duty
    /// (the largest bounded consumer) writes 11 metric rows per estate per
    /// 24 h cadence, and the default retention window is 7 days
    /// (`ManagerConfig.defaultRetentionWindow`) — steady state ≈ 77 rows per
    /// estate. 8192 gives headroom for >100 estates at default retention, or
    /// ~2 estate-years of daily samples with retention disabled.
    ///
    /// The nil-limit path is not capped: full-history consumers rely on its
    /// unbounded ascending read.
    public static let maxMetricRowsPerNamedQuery = 8_192
}
