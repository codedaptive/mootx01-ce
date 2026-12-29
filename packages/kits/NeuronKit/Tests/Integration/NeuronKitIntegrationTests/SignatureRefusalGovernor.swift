import Foundation
import GeniusLocusKit
@testable import NeuronKit

func signatureRefusalGovernor(
    _ state: SignatureRefusalState, analytics: Bool = true, topology: Bool = true
) -> AutonomicGovernor {
    let fake = FakeGovernorSubstrate()
    let handler: (@Sendable (Date) async throws -> Void)?
    if analytics {
        handler = { _ in await state.record(.analytics) }
    } else {
        handler = nil
    }
    let snapshot: (@Sendable (Date, String?, Date?) async throws -> TopologySnapshotDutyOutcome)?
    if topology {
        snapshot = { now, _, _ in
            await state.record(.topology)
            return TopologySnapshotDutyOutcome(
                token: TopologyInputsToken(unchangedFingerprint: "snapshot"), inputsReadAt: now)
        }
    } else {
        snapshot = nil
    }
    return AutonomicGovernor(
        substrate: GovernorSubstrate(
            dreamingQueuePendingCount: { [queue = fake.queue] in await queue.pending },
            signalTick: { _ in },
            graphAnalytics: handler,
            topologyChangeSignature: { try await state.read() },
            graphCentralityScan: { _ in await state.record(.centrality) },
            preferenceScan: { _ in },
            topologySnapshot: snapshot,
            sweepStaleInFlightJobs: { _ in }),
        daemonSeams: GovernorDaemonSeams(
            dreamingReader: GovernorFakeDreamingReader(queue: fake.queue),
            dreamingSink: fake.dreamingSink,
            rewardSource: RecallTraceRewardSource(),
            dreamingPolicyStore: InMemoryDreamingPolicyStore(),
            growthProbe: nil,
            thetaRetrainHook: nil,
            maintenanceReader: GovernorFakeMaintenanceReader(),
            maintenanceSink: GovernorFakeMaintenanceSink(),
            maintenancePolicyStore: InMemoryMaintenancePolicyStore(),
            performanceHealthDuty: nil),
        hnswMaintenance: nil,
        baseTickMs: 0,
        graphAnalyticsIntervalMs: 600_000,
        graphCentralityIntervalMs: 600_000,
        preferenceIntervalMs: 600_000,
        topologyCadenceMs: 600_000,
        poolReduceCadenceMs: Int.max,
        topologyFingerprintLoader: nil,
        topologyGate: nil,
        poolDirectory: nil,
        poolTableArtifactURL: nil,
        gcSweepIntervalMs: Int.max,
        clock: { Date(timeIntervalSince1970: 5_000_000) },
        sessionIDSource: { "signature-refusal" })
}
