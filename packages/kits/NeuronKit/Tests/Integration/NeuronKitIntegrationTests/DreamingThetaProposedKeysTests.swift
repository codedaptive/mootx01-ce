import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

private let settlementTime = Date(timeIntervalSince1970: 1_800_000_000)
private let settlementPolicy = DreamingPolicy(minSuccessRate: 0.1, minConfidence: 0.1, minAttempts: 1, tickIntervalMs: 30_000)

private func settlementTunnel() -> Tunnel {
    Tunnel(id: "T1", sourceWing: "w", sourceRoom: "r", sourceDrawerId: "a",
           targetWing: "w", targetRoom: "r", targetDrawerId: "b", label: "related",
           kind: .references, addedBy: "test", filedAt: settlementTime)
}

private actor SettlementReader: DreamingSubstrateReader {
    var traces: [RecallTraceItem] = ["a", "b"].map {
        RecallTraceItem(target: $0, recalledAt: settlementTime, operationalBitmap: RecallTraceItem.flagUsed)
    }
    var declared: [Tunnel]
    var dreamed: [Tunnel]
    var tunnelReads = 0
    init(declared: [Tunnel] = [], dreamed: [Tunnel] = []) {
        self.declared = declared
        self.dreamed = dreamed
    }
    func clearTunnels() { declared = []; dreamed = [] }
    func clearTraces() { traces = [] }
    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] { traces }
    func drainDreamingWindow() async throws -> [[String]] { [] }
    func existingTunnels() async throws -> [Tunnel] { tunnelReads += 1; return declared }
    func dreamedActiveTunnels() async throws -> [Tunnel] { tunnelReads += 1; return dreamed }
}

private actor SettlementSink: DreamingProposalSink {
    func propose(_ frame: ProposeFrame, now: Date) async throws {}
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
    func pruneRecallTraces(olderThan: Date) async throws -> Int { 0 }
}

private func settlementDaemon(_ reader: SettlementReader, proposed: [String] = ["a|b"]) async throws -> DreamingDaemon {
    let store = InMemoryDreamingPolicyStore(settlementPolicy)
    try await store.saveDaemonState(DreamingDaemonState(lastTickAt: nil, proposedKeys: proposed,
        lastReindexVocab: -1, consolidated: [:], cycleCount: 0))
    let daemon = DreamingDaemon(reader: reader, sink: SettlementSink(), rewardSource: RecallTraceRewardSource(),
                                 policyStore: store, policy: settlementPolicy)
    try await daemon.loadPersistedPolicy()
    return daemon
}

@Suite struct DreamingThetaProposedKeysTests {
    @Test func activeDreamedTunnelSettlesKey() async throws {
        let daemon = try await settlementDaemon(SettlementReader(dreamed: [settlementTunnel().withDreamedProvenance()]))
        _ = try await daemon.runThetaCycle(now: settlementTime)
        #expect(await daemon.currentDaemonState_testOnly().proposedKeys == [])
    }

    @Test func activeDeclaredTunnelSettlesKey() async throws {
        let daemon = try await settlementDaemon(SettlementReader(declared: [settlementTunnel()]))
        _ = try await daemon.runThetaCycle(now: settlementTime)
        #expect(await daemon.currentDaemonState_testOnly().proposedKeys == [])
    }

    @Test func missingTunnelKeepsKey() async throws {
        let daemon = try await settlementDaemon(SettlementReader())
        _ = try await daemon.runThetaCycle(now: settlementTime)
        #expect(await daemon.currentDaemonState_testOnly().proposedKeys == ["a|b"])
    }

    @Test func goneTunnelAllowsReproposal() async throws {
        let reader = SettlementReader(declared: [settlementTunnel()])
        let daemon = try await settlementDaemon(reader)
        _ = try await daemon.runThetaCycle(now: settlementTime)
        await reader.clearTunnels()
        let report = try #require(await daemon.runThetaCycle(now: settlementTime.addingTimeInterval(86_401)))
        #expect(report.proposalsEmitted.count == 1)
        #expect(report.proposalsEmitted.first?.justification?.contains("a↔b") == true)
        #expect(await daemon.currentDaemonState_testOnly().proposedKeys == ["a|b"])
    }

    @Test func settlementDoesNotChangeDuplicateCount() async throws {
        let withKey = try await settlementDaemon(SettlementReader(declared: [settlementTunnel()]))
        let withoutKey = try await settlementDaemon(SettlementReader(declared: [settlementTunnel()]), proposed: [])
        let settled = try #require(await withKey.runThetaCycle(now: settlementTime))
        let baseline = try #require(await withoutKey.runThetaCycle(now: settlementTime))
        #expect(settled.suppressedDuplicates == 1)
        #expect(baseline.suppressedDuplicates == 1)
        #expect(await withKey.currentDaemonState_testOnly().proposedKeys == [])
    }

    @Test func noDataDoesNotReadTunnelsOrSettle() async throws {
        let reader = SettlementReader(declared: [settlementTunnel()])
        await reader.clearTraces()
        let daemon = try await settlementDaemon(reader)
        _ = try await daemon.runThetaCycle(now: settlementTime)
        #expect(await reader.tunnelReads == 0)
        #expect(await daemon.currentDaemonState_testOnly().proposedKeys == ["a|b"])
    }
}
