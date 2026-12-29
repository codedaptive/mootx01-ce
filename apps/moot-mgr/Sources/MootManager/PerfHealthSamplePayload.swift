// PerfHealthSamplePayload.swift
//
// Wire type for GET /api/perf-health (MOOT_MGR SPEC §13). Display only, per D6;
// metadata only, no rung or memory content.

import Foundation
import ObserverSink

// MARK: - Current sample (all 11 metrics)

/// The most recent daily performance-health sample for the matching estate set.
///
/// All timing fields are in milliseconds. All values are audit-derived from the
/// estate's captured audit events via `EstatePerformanceHealthDuty` (D6
/// (docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md)).
///
/// Fields are `nil` when the duty has not yet produced a sample (estate is new
/// or the daily cadence has not yet fired).
public struct PerfHealthSamplePayload: Encodable, Sendable, Equatable {
    /// ISO-8601 `ts` of the anchor row this sample is built from (`anchor.ts` in
    /// `MootManager.perfHealthPayload`). The anchor is the newest
    /// `neuronkit.perf_health.ingest_p50_ms` row; when no such row exists, the
    /// newest perf-health row of any name. Both are scoped to the requested
    /// estate when one is given. The other fields are each metric's own newest
    /// row, so their timestamps may differ from this one.
    public let ts: String
    /// INGEST p50 duration (ms), audit-derived.
    public let ingestP50Ms: Double?
    /// INGEST p95 duration (ms), audit-derived.
    public let ingestP95Ms: Double?
    /// CYCLE vector-tier p50 duration (ms), audit-derived.
    public let cycleVectorP50Ms: Double?
    /// CYCLE vector-tier p95 duration (ms), audit-derived.
    public let cycleVectorP95Ms: Double?
    /// CYCLE novel-tier p50 duration (ms), audit-derived.
    public let cycleNovelP50Ms: Double?
    /// CYCLE novel-tier p95 duration (ms), audit-derived.
    public let cycleNovelP95Ms: Double?
    /// Count of novel-tier cycles that exceeded the unbounded threshold, audit-derived.
    public let cycleNovelUnbounded: Double?
    /// CYCLE dreamt-tier p50 duration (ms), audit-derived.
    public let cycleDreamtP50Ms: Double?
    /// CYCLE dreamt-tier p95 duration (ms), audit-derived.
    public let cycleDreamtP95Ms: Double?
    /// Count of dreamt-tier cycles that exceeded the unbounded threshold, audit-derived.
    public let cycleDreamtUnbounded: Double?
    /// Count of ingest capture events measured in this duty window, audit-derived.
    public let ingestSampleCount: Double?

    public init(
        ts: String,
        ingestP50Ms: Double?,
        ingestP95Ms: Double?,
        cycleVectorP50Ms: Double?,
        cycleVectorP95Ms: Double?,
        cycleNovelP50Ms: Double?,
        cycleNovelP95Ms: Double?,
        cycleNovelUnbounded: Double?,
        cycleDreamtP50Ms: Double?,
        cycleDreamtP95Ms: Double?,
        cycleDreamtUnbounded: Double?,
        ingestSampleCount: Double?
    ) {
        self.ts = ts
        self.ingestP50Ms = ingestP50Ms
        self.ingestP95Ms = ingestP95Ms
        self.cycleVectorP50Ms = cycleVectorP50Ms
        self.cycleVectorP95Ms = cycleVectorP95Ms
        self.cycleNovelP50Ms = cycleNovelP50Ms
        self.cycleNovelP95Ms = cycleNovelP95Ms
        self.cycleNovelUnbounded = cycleNovelUnbounded
        self.cycleDreamtP50Ms = cycleDreamtP50Ms
        self.cycleDreamtP95Ms = cycleDreamtP95Ms
        self.cycleDreamtUnbounded = cycleDreamtUnbounded
        self.ingestSampleCount = ingestSampleCount
    }
}
