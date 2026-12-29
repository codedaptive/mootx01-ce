import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

private let thetaTestTime = Date(timeIntervalSince1970: 1_800_000_000)
private let thetaPolicy = DreamingPolicy(
    minSuccessRate: 0.1, minConfidence: 0.1, minAttempts: 1, tickIntervalMs: 30_000
)

private func thetaTrace(_ id: String) -> RecallTraceItem {
    RecallTraceItem(target: id, recalledAt: thetaTestTime, operationalBitmap: RecallTraceItem.flagUsed)
}

private func thetaTunnel() -> Tunnel {
    Tunnel(
        id: "T1", sourceWing: "w", sourceRoom: "r", sourceDrawerId: "a",
        targetWing: "w", targetRoom: "r", targetDrawerId: "b",
        label: "related", kind: .references, addedBy: "test", filedAt: thetaTestTime
    )
}

private actor ThetaDeclaredReader: DreamingSubstrateReader {
    var traces: [RecallTraceItem]
    var existing: [Tunnel]
    var active: [Tunnel]

    init(traces: [RecallTraceItem], existing: [Tunnel] = [], active: [Tunnel] = []) {
        self.traces = traces
        self.existing = existing
        self.active = active
    }

    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] { traces }
    func drainDreamingWindow() async throws -> [[String]] { [] }
    func existingTunnels() async throws -> [Tunnel] { existing }
    func dreamedActiveTunnels() async throws -> [Tunnel] { active }

    func setEvidence(_ traces: [RecallTraceItem], existing: [Tunnel]) {
        self.traces = traces
        self.existing = existing
    }
}

private actor ThetaDeclaredSink: DreamingProposalSink {
    private(set) var proposals: [ProposeFrame] = []
    func propose(_ frame: ProposeFrame, now: Date) async throws { proposals.append(frame) }
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
    func pruneRecallTraces(olderThan: Date) async throws -> Int { 0 }
}

private func thetaDaemon(
    reader: ThetaDeclaredReader, sink: ThetaDeclaredSink, store: InMemoryDreamingPolicyStore
) -> DreamingDaemon {
    DreamingDaemon(
        reader: reader, sink: sink, rewardSource: RecallTraceRewardSource(),
        policyStore: store, policy: thetaPolicy
    )
}

@Suite struct DreamingThetaDeclaredSuppressionTests {
    @Test func thetaActiveDeclaredTunnelSuppressesPair() async throws {
        let reader = ThetaDeclaredReader(traces: [thetaTrace("a"), thetaTrace("b")], existing: [thetaTunnel()])
        let sink = ThetaDeclaredSink()
        let store = InMemoryDreamingPolicyStore(thetaPolicy)
        let daemon = thetaDaemon(reader: reader, sink: sink, store: store)

        let report = try #require(await daemon.runThetaCycle(now: thetaTestTime))
        #expect(await sink.proposals.isEmpty)
        #expect(report.suppressedDuplicates == 1)

        await reader.setEvidence([thetaTrace("c"), thetaTrace("d")], existing: [thetaTunnel().withRetired()])
        _ = try await daemon.runThetaCycle(now: thetaTestTime.addingTimeInterval(86_401))
        let proposals = await sink.proposals
        #expect(proposals.count == 1)
        #expect(proposals.first?.target == "c")
        #expect(proposals.first?.justification?.contains("c↔d") == true)
        #expect(!proposals.contains { $0.justification?.contains("a↔b") == true })
        let state = await daemon.currentDaemonState_testOnly()
        #expect(!state.proposedKeys.contains("a|b"))

        await reader.setEvidence([thetaTrace("a"), thetaTrace("b")], existing: [thetaTunnel().withRetired()])
        _ = try await daemon.runThetaCycle(now: thetaTestTime.addingTimeInterval(172_802))
        let afterRetirement = await sink.proposals
        #expect(afterRetirement.count == 2)
        #expect(afterRetirement.last?.justification?.contains("a↔b") == true)
    }

    @Test func thetaRetiredDeclaredTunnelDoesNotSuppressPair() async throws {
        let reader = ThetaDeclaredReader(traces: [thetaTrace("a"), thetaTrace("b")], existing: [thetaTunnel().withRetired()])
        let sink = ThetaDeclaredSink()
        let daemon = thetaDaemon(reader: reader, sink: sink, store: InMemoryDreamingPolicyStore(thetaPolicy))
        let report = try #require(await daemon.runThetaCycle(now: thetaTestTime))
        let proposals = await sink.proposals
        #expect(proposals.count == 1)
        #expect(proposals.first?.justification?.contains("a↔b") == true)
        #expect(report.suppressedDuplicates == 0)
    }

    @Test func thetaTombstonedDeclaredTunnelDoesNotSuppressPair() async throws {
        let tunnel = Tunnel(
            id: "T1", sourceWing: "w", sourceRoom: "r", sourceDrawerId: "a",
            targetWing: "w", targetRoom: "r", targetDrawerId: "b",
            label: "related", kind: .references, addedBy: "test", filedAt: thetaTestTime,
            tombstonedAt: thetaTestTime
        )
        let reader = ThetaDeclaredReader(traces: [thetaTrace("a"), thetaTrace("b")], existing: [tunnel])
        let sink = ThetaDeclaredSink()
        let daemon = thetaDaemon(reader: reader, sink: sink, store: InMemoryDreamingPolicyStore(thetaPolicy))
        let report = try #require(await daemon.runThetaCycle(now: thetaTestTime))
        let proposals = await sink.proposals
        #expect(proposals.count == 1)
        #expect(proposals.first?.justification?.contains("a↔b") == true)
        #expect(report.suppressedDuplicates == 0)
    }

    @Test func thetaActiveDreamedTunnelSuppressesPair() async throws {
        let reader = ThetaDeclaredReader(
            traces: [thetaTrace("a"), thetaTrace("b")], active: [thetaTunnel().withDreamedProvenance()]
        )
        let sink = ThetaDeclaredSink()
        let daemon = thetaDaemon(reader: reader, sink: sink, store: InMemoryDreamingPolicyStore(thetaPolicy))
        let report = try #require(await daemon.runThetaCycle(now: thetaTestTime))
        #expect(await sink.proposals.isEmpty)
        #expect(report.suppressedDuplicates == 1)
    }

    @Test func thetaPriorProposalSuppressionUnchanged() async throws {
        let reader = ThetaDeclaredReader(traces: [thetaTrace("a"), thetaTrace("b")])
        let sink = ThetaDeclaredSink()
        let store = InMemoryDreamingPolicyStore(thetaPolicy)
        let daemon = thetaDaemon(reader: reader, sink: sink, store: store)
        _ = try await daemon.runThetaCycle(now: thetaTestTime)
        let firstProposals = await sink.proposals
        #expect(firstProposals.count == 1)
        #expect(firstProposals.first?.justification?.contains("a↔b") == true)

        let restarted = thetaDaemon(reader: reader, sink: sink, store: store)
        try await restarted.loadPersistedPolicy()
        let report = try #require(await restarted.runThetaCycle(now: thetaTestTime.addingTimeInterval(86_401)))
        #expect(await sink.proposals.count == 1)
        #expect(report.suppressedDuplicates == 1)
    }

    @Test func thetaNonActiveLifecycleDeclaredTunnelDoesNotSuppressPair() async throws {
        let reader = ThetaDeclaredReader(
            traces: [thetaTrace("a"), thetaTrace("b")], existing: [thetaTunnel().withLifecycle(.proposed)]
        )
        let sink = ThetaDeclaredSink()
        let daemon = thetaDaemon(reader: reader, sink: sink, store: InMemoryDreamingPolicyStore(thetaPolicy))
        let report = try #require(await daemon.runThetaCycle(now: thetaTestTime))
        let proposals = await sink.proposals
        #expect(proposals.count == 1)
        #expect(proposals.first?.justification?.contains("a↔b") == true)
        #expect(report.suppressedDuplicates == 0)
    }
}
