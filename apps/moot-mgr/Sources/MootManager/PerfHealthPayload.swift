// PerfHealthPayload.swift
//
// Wire type for GET /api/perf-health.
//
// The Perf Health panel surfaces the daily performance-health indicator
// written by NeuronKit's EstatePerformanceHealthDuty into
// PersistenceStatsSink. One current sample (all 11 metric fields,
// audit-derived) and an ingest-p50 trend series (oldest first, capped at
// the newest 366 points) are exposed. The store query is bounded to the
// newest `StatsStore.maxMetricRowsPerNamedQuery` rows.
//
// D6 boundary (docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md):
//   display only — no alert thresholds, no general query surface.
//   Daily samples + retained trend are approved.
//
// Content-safety: only metadata crosses this surface — timing durations as
// Double (ms), unbounded counts as Double, ISO-8601 timestamps. No rung or
// memory content (MOOT_MGR SPEC §13, GET /api/perf-health; HTTPReadAPI.swift SECURITY BOUNDARY).

import Foundation
import ObserverSink

// MARK: - Top-level payload

/// `GET /api/perf-health` — daily performance-health indicator with trend.
///
/// Sources the audit-derived timing samples written by
/// `EstatePerformanceHealthDuty` into `PersistenceStatsSink`.
///
/// D6 (docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md) boundary:
/// display only, no alerting, no general query surface.
public struct PerfHealthPayload: Encodable, Sendable, Equatable {
    /// True when the manager has not been started (store unavailable).
    public let pending: Bool
    /// Estate UUID filter applied to this response.
    /// `nil` when no filter was requested (data across all estates).
    public let estate: String?
    /// Most recent audit-derived sample for the matching estate set.
    /// `nil` when no samples exist (duty has not run yet).
    public let latestSample: PerfHealthSamplePayload?
    /// Ingest p50 trend series, oldest first (one point per duty run).
    /// Reflects the `estate` filter when supplied.
    public let trend: [PerfHealthTrendPointPayload]

    public init(
        pending: Bool,
        estate: String?,
        latestSample: PerfHealthSamplePayload?,
        trend: [PerfHealthTrendPointPayload]
    ) {
        self.pending = pending
        self.estate = estate
        self.latestSample = latestSample
        self.trend = trend
    }
}
