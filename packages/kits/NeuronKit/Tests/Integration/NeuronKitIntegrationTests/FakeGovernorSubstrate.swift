// FakeGovernorSubstrate.swift
//
// A fake estate for AutonomicGovernor's internal init. A governor built over
// it reaches no estate: the dreaming queue is an in-memory count, the dreaming
// sink records the cycle brackets it is handed, the policy stores are the
// in-memory ones, and the other estate reads and duties are no-ops unless a
// test supplies a graph-analytics handler. No growth probe, THETA retrain hook
// or performance-health duty is wired; centrality, preference and topology
// duties do nothing. Tests can also supply HNSW maintenance and pool paths.

import Foundation
import GeniusLocusKit
@testable import NeuronKit

/// The dreaming queue the fake reports to the governor's ALPHA gate. It starts
/// unmounted (nil), as an estate's queue does before its first external-origin
/// recall. `enqueue()` mounts it and adds one job. The fake dreaming reader's
/// drain empties a mounted queue to 0, as the estate drain does.
actor FakeGovernorDreamingQueue {
    private(set) var pending: Int? = nil

    /// Adds one pending job, mounting the queue on first use.
    func enqueue() {
        pending = (pending ?? 0) + 1
    }

    /// Empties a mounted queue to 0. An unmounted queue stays nil.
    func drain() {
        if pending != nil { pending = 0 }
    }
}

/// One dream-cycle bracket call the dreaming daemon made on the fake sink.
struct GovernorFakeBracket: Equatable, Sendable {
    /// "start" for `dreamCycleWillStart`, "end" for `dreamCycleDidEnd`.
    let hook: String
    let sessionID: String
}

/// Dreaming reader over the fake queue: no traces, no tunnels, and a drain that
/// empties the queue and yields no co-recall windows.
struct GovernorFakeDreamingReader: DreamingSubstrateReader {
    let queue: FakeGovernorDreamingQueue

    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] { [] }

    func drainDreamingWindow() async throws -> [[String]] {
        await queue.drain()
        return []
    }

    func existingTunnels() async throws -> [Tunnel] { [] }
}

/// Dreaming sink that writes nothing and records each cycle bracket in order.
actor GovernorFakeDreamingSink: DreamingProposalSink {
    private(set) var brackets: [GovernorFakeBracket] = []

    func propose(_ frame: ProposeFrame, now: Date) async throws {}

    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}

    func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int { 0 }

    func dreamCycleWillStart(sessionID: String, now: Date) async {
        brackets.append(GovernorFakeBracket(hook: "start", sessionID: sessionID))
    }

    func dreamCycleDidEnd(sessionID: String, now: Date) async {
        brackets.append(GovernorFakeBracket(hook: "end", sessionID: sessionID))
    }
}

/// Maintenance reader over an empty estate. The governor tick never pumps the
/// maintenance daemon, so these reads are not reached by the governor tests.
struct GovernorFakeMaintenanceReader: MaintenanceSubstrateReader {
    func activeDrawers() async throws -> [Drawer] { [] }
    func allActiveDrawers() async throws -> [Drawer] { [] }
    func tombstonedDrawers() async throws -> [Drawer] { [] }
    func learnedReferences() async throws -> [LearnedReferenceObservation] { [] }
    func currentAuditLog() async throws -> UnifiedAuditLog { UnifiedAuditLog() }
    func qidPendingDrawers(limit: Int) async throws -> [Drawer] { [] }
}

/// Maintenance sink that writes nothing.
struct GovernorFakeMaintenanceSink: MaintenanceProposalSink {
    func propose(_ frame: ProposeFrame, now: Date) async throws {}
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
    func updateEnrichmentStatus(rowID: RowID, newProvenance: Int64, now: Date) async throws {}
}

/// One fake estate: the queue a test drives and the sink it reads back.
struct FakeGovernorSubstrate {
    let queue = FakeGovernorDreamingQueue()
    let dreamingSink = GovernorFakeDreamingSink()

    /// Builds a governor over this fake through the internal init.
    ///
    /// The centrality, preference and topology cadences are always Int.max, and
    /// no topology duty or fingerprint loader is wired. The parameter defaults
    /// park each remaining duty for a test that does not drive it: Int.max
    /// cadences, no handlers, no pool paths. A duty with no prior fire is still
    /// due on the first tick whatever its cadence. These are test defaults, not
    /// the public init's production defaults.
    func makeGovernor(
        baseTickMs: Int = 0, signalTick: @escaping @Sendable (Date) async throws -> Void = { _ in },
        graphAnalyticsIntervalMs: Int = Int.max,
        graphAnalytics: (@Sendable (Date) async throws -> Void)? = nil,
        topologyChangeSignature: @escaping @Sendable () async throws -> String = { UUID().uuidString },
        hnswMaintenance: (any HNSWGraphMaintenance)? = nil,
        poolReduceCadenceMs: Int = Int.max,
        poolDirectory: URL? = nil,
        poolTableArtifactURL: URL? = nil,
        gcSweepIntervalMs: Int = Int.max,
        sessionIDSource: @escaping @Sendable () -> String = { UUID().uuidString.lowercased() }
    ) -> AutonomicGovernor {
        AutonomicGovernor(
            substrate: GovernorSubstrate(
                dreamingQueuePendingCount: { [queue] in await queue.pending },
                signalTick: signalTick,
                graphAnalytics: graphAnalytics,
                topologyChangeSignature: topologyChangeSignature,
                graphCentralityScan: { _ in },
                preferenceScan: { _ in },
                topologySnapshot: nil,
                sweepStaleInFlightJobs: { _ in }),
            daemonSeams: GovernorDaemonSeams(
                dreamingReader: GovernorFakeDreamingReader(queue: queue),
                dreamingSink: dreamingSink,
                rewardSource: RecallTraceRewardSource(),
                dreamingPolicyStore: InMemoryDreamingPolicyStore(),
                growthProbe: nil,
                thetaRetrainHook: nil,
                maintenanceReader: GovernorFakeMaintenanceReader(),
                maintenanceSink: GovernorFakeMaintenanceSink(),
                maintenancePolicyStore: InMemoryMaintenancePolicyStore(),
                performanceHealthDuty: nil),
            hnswMaintenance: hnswMaintenance,
            baseTickMs: baseTickMs,
            graphAnalyticsIntervalMs: graphAnalyticsIntervalMs,
            graphCentralityIntervalMs: Int.max,
            preferenceIntervalMs: Int.max,
            topologyCadenceMs: Int.max,
            poolReduceCadenceMs: poolReduceCadenceMs,
            topologyFingerprintLoader: nil,
            topologyGate: nil,
            poolDirectory: poolDirectory,
            poolTableArtifactURL: poolTableArtifactURL,
            gcSweepIntervalMs: gcSweepIntervalMs,
            clock: { Date() },
            sessionIDSource: sessionIDSource)
    }
}
