// QueueStats.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

// MARK: - QueueStats (nested in EstatePayload)

/// Queue backpressure snapshot for one estate (MOOT_MGR INTERFACE §2, QueueStats).
///
/// All fields are optional: absent when no queue metric samples exist yet for
/// this estate. Populated by MootManager.estatesPayload() from the latest
/// queue.* and locuskit.gate.* metric samples in the stats store.
public struct QueueStats: Codable, Sendable, Equatable {
    /// Pending job count at the last drain snapshot.
    public let depth: Double?
    /// Jobs claimed by the last drain call.
    public let drainCount: Double?
    /// True when the queue was non-empty but drain returned 0 (backpressure signal).
    public let idleNonempty: Bool?
    /// Median drain latency in milliseconds over the recent sampling window.
    public let latencyP50Ms: Double?
    /// 95th-percentile drain latency in milliseconds over the recent sampling window.
    public let latencyP95Ms: Double?
    /// Age of the head-of-line job in seconds at last drain snapshot.
    public let headOfLineAgeS: Double?
    /// Cumulative gate admits (locuskit.gate.admit_count, latest sample value).
    public let gateAdmitCount: Double?
    /// Cumulative gate rejects (locuskit.gate.reject_count, latest sample value).
    public let gateRejectCount: Double?

    public init(
        depth: Double?,
        drainCount: Double?,
        idleNonempty: Bool?,
        latencyP50Ms: Double?,
        latencyP95Ms: Double?,
        headOfLineAgeS: Double?,
        gateAdmitCount: Double?,
        gateRejectCount: Double?
    ) {
        self.depth = depth
        self.drainCount = drainCount
        self.idleNonempty = idleNonempty
        self.latencyP50Ms = latencyP50Ms
        self.latencyP95Ms = latencyP95Ms
        self.headOfLineAgeS = headOfLineAgeS
        self.gateAdmitCount = gateAdmitCount
        self.gateRejectCount = gateRejectCount
    }
}
