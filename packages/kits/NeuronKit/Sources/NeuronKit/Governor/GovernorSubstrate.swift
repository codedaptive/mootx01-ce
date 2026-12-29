// GovernorSubstrate.swift
//
// The internal seam between AutonomicGovernor and the estate it governs.
//
// The governor reaches its estate in two ways: the reads and duties its tick
// drives directly (`GovernorSubstrate`), and the readers, sinks and stores it
// builds its two daemons from (`GovernorDaemonSeams`). The public governor init
// binds both to a live GeniusLocusKit and EstateHandle through the `estate`
// factories (`GovernorSubstrate.estate` below, `GovernorDaemonSeams.estate` in
// GovernorDaemonSeams.swift); the internal init takes them as given, so tests drive the
// tick, run and stop paths over fakes with no estate. `GovernorGraphSubstrate`
// binds the graph-centrality and topology duties' individual reads and writes,
// so their computation and watermark ordering can also run without an estate.

import Foundation
import GeniusLocusKit
import LocusKit
import struct SubstrateTypes.AuditEvent

/// The estate reads and duties the governor's tick drives, each already bound
/// to one estate. The timed duties receive the tick's injected `now`.
struct GovernorSubstrate: Sendable {
    /// Pending dreaming-queue job count. Nil when the queue is not yet mounted.
    let dreamingQueuePendingCount: @Sendable () async -> Int?
    /// Drives the estate's standing-signal scheduler. The estate binding throws
    /// `GeniusLocusKitError.schedulerNotStarted` when no signal is registered;
    /// the tick treats that error as benign.
    let signalTick: @Sendable (Date) async throws -> Void
    /// The host's graph-analytics scan. Nil when the host injected no handler,
    /// so the cadence gate advances with no duty to run.
    let graphAnalytics: (@Sendable (Date) async throws -> Void)?
    let topologyChangeSignature: @Sendable () async throws -> String
    /// The graph-centrality producer duty.
    let graphCentralityScan: @Sendable (Date) async throws -> Void
    /// The preference producer duty.
    let preferenceScan: @Sendable (Date) async throws -> Void
    let topologySnapshot: (@Sendable (Date, String?, Date?) async throws -> TopologySnapshotDutyOutcome)?
    /// Reclaims orphaned in-flight queue rows for streams whose drainer died.
    let sweepStaleInFlightJobs: @Sendable (Date) async -> Void

    /// Binds every read and duty to `kit` and `handle`, as the public governor
    /// init does.
    ///
    /// - Parameters:
    ///   - kit: The live GeniusLocusKit actor.
    ///   - handle: The governed estate.
    ///   - graphAnalyticsHandler: The host's graph-analytics handler, or nil.
    ///   - topologyHandler: Receives each computed topology snapshot, or nil.
    ///   - topologySnapshotLoader: Loads the previous persisted snapshot for
    ///     reprojection, or nil.
    static func estate(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        graphAnalyticsHandler: (@Sendable (GeniusLocusKit, EstateHandle, Date) async throws -> Void)?,
        topologyHandler: (@Sendable (String, Date, Data, String) async -> Void)?,
        topologySnapshotLoader: (@Sendable () async -> Data?)?
    ) -> GovernorSubstrate {
        var graphAnalytics: (@Sendable (Date) async throws -> Void)? = nil
        if let handler = graphAnalyticsHandler {
            graphAnalytics = { now in try await handler(kit, handle, now) }
        }
        var topologySnapshot: (@Sendable (Date, String?, Date?) async throws -> TopologySnapshotDutyOutcome)? = nil
        if let handler = topologyHandler {
            topologySnapshot = { now, previousFingerprint, lastInputsReadAt in
                try await AutonomicGovernor.topologySnapshotDutyImpl(
                    substrate: .estate(kit: kit, handle: handle), now: now,
                    previousFingerprint: previousFingerprint,
                    previousSnapshotLoader: topologySnapshotLoader,
                    lastInputsReadAt: lastInputsReadAt,
                    inputsReadWindowMs: autonomicGovernorGraphWindowMs,
                    handler: handler)
            }
        }
        return GovernorSubstrate(
            dreamingQueuePendingCount: { await kit.dreamingQueuePendingCount(for: handle) },
            signalTick: { now in try await kit.signalTick(in: handle, now: now) },
            graphAnalytics: graphAnalytics,
            topologyChangeSignature: { try await kit.topologyChangeSignature(for: handle) },
            graphCentralityScan: { now in
                try await AutonomicGovernor.graphCentralityScan(kit: kit, handle: handle, now: now)
            },
            preferenceScan: { now in
                try await AutonomicGovernor.preferenceScan(kit: kit, handle: handle, now: now)
            },
            topologySnapshot: topologySnapshot,
            sweepStaleInFlightJobs: { now in await kit.sweepStaleInFlightJobs(for: handle, now: now) })
    }
}
