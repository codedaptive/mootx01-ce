// PerfHealthTrendPointPayload.swift
//
// Wire type for GET /api/perf-health (MOOT_MGR SPEC §13). Display only, per D6;
// metadata only, no rung or memory content.

import Foundation
import ObserverSink

// MARK: - Trend point

/// One point in the ingest-p50 trend series.
///
/// Each point corresponds to one stored `ingest_p50_ms` row, written by the
/// daily `EstatePerformanceHealthDuty` run.
/// Values are audit-derived from the estate's captured audit events. Display
/// only, per D6 (docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md).
public struct PerfHealthTrendPointPayload: Encodable, Sendable, Equatable {
    /// ISO-8601 timestamp of the stored ingest_p50_ms row this point is read from.
    public let ts: String
    /// Ingest p50 duration in milliseconds, audit-derived.
    public let ingestP50Ms: Double

    public init(ts: String, ingestP50Ms: Double) {
        self.ts = ts
        self.ingestP50Ms = ingestP50Ms
    }
}
