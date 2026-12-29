import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

private let testTime = Date(timeIntervalSince1970: 1_800_000_000)

private func tunnel(tombstonedAt: Date? = nil) -> Tunnel {
    Tunnel(
        id: "T1", sourceWing: "w", sourceRoom: "r", sourceDrawerId: "a",
        targetWing: "w", targetRoom: "r", targetDrawerId: "b",
        label: "related", kind: .references, addedBy: "test", filedAt: testTime,
        tombstonedAt: tombstonedAt
    )
}

private func trace(_ id: String) -> RecallTraceItem {
    RecallTraceItem(target: id, recalledAt: testTime, operationalBitmap: RecallTraceItem.flagUsed)
}

private actor AlphaReader: DreamingSubstrateReader {
    var traces: [RecallTraceItem]
    var windows: [[String]]
    var existing: [Tunnel]
    var active: [Tunnel]

    init(traces: [RecallTraceItem], windows: [[String]], existing: [Tunnel] = [], active: [Tunnel] = []) {
        self.traces = traces
        self.windows = windows
        self.existing = existing
        self.active = active
    }

    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] { traces }
    func drainDreamingWindow() async throws -> [[String]] {
        let result = windows
        windows = []
        return result
    }
    func existingTunnels() async throws -> [Tunnel] { existing }
    func dreamedActiveTunnels() async throws -> [Tunnel] { active }

    func afterRetirement(_ retired: Tunnel) {
        active = []
        existing = [retired]
        traces = [trace("a"), trace("b")]
        windows = [["a", "b"], ["a", "b"], ["a", "b"]]
    }
}

private actor AlphaSink: DreamingProposalSink {
    private(set) var writes: [[DreamTunnelPair]] = []
    private(set) var retired: [String] = []
    func writeDreamedTunnels(_ pairs: [DreamTunnelPair], changedBy: String, now: Date) async throws {
        writes.append(pairs)
    }
    func retireTunnel(id: String, changedBy: String, now: Date) async throws { retired.append(id) }
    func propose(_ frame: ProposeFrame, now: Date) async throws {}
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
    func pruneRecallTraces(olderThan: Date) async throws -> Int { 0 }
}

@Suite struct DreamingAlphaDeclaredSuppressionTests {
    @Test func alphaDeclaredTunnelSuppressesPair() async throws {
        try await withSharedIntellectusLock {
            let reader = AlphaReader(
                traces: [trace("a"), trace("b"), trace("c"), trace("d")],
                windows: [["a", "b"], ["a", "b"], ["a", "b"],
                          ["c", "d"], ["c", "d"], ["c", "d"]],
                existing: [tunnel()]
            )
            let sink = AlphaSink()
            let daemon = NeuronKit.dreamingDaemon(reader: reader, sink: sink, policyStore: InMemoryDreamingPolicyStore())
            let report = try await daemon.triggerDreamingCycle(now: testTime, sessionID: "declared")
            #expect(report.dreamedTunnelPairs == [DreamTunnelPair(sourceDrawerID: "c", targetDrawerID: "d")])
            #expect(await sink.writes == [[DreamTunnelPair(sourceDrawerID: "c", targetDrawerID: "d")]])
            #expect(report.suppressedDuplicates == 1)
        }
    }

    @Test(arguments: [false, true]) func alphaRetiredDeclaredTunnelSuppressesPair(proposed: Bool) async throws {
        try await withSharedIntellectusLock {
            let retired = proposed ? tunnel().withRetired().withLifecycle(.proposed) : tunnel().withRetired()
            let reader = AlphaReader(
                traces: [trace("a"), trace("b"), trace("c"), trace("d")],
                windows: [["a", "b"], ["a", "b"], ["a", "b"],
                          ["c", "d"], ["c", "d"], ["c", "d"]],
                existing: [retired]
            )
            let sink = AlphaSink()
            let daemon = NeuronKit.dreamingDaemon(reader: reader, sink: sink, policyStore: InMemoryDreamingPolicyStore())
            let report = try await daemon.triggerDreamingCycle(now: testTime, sessionID: "retired-declared")
            #expect(report.dreamedTunnelPairs == [DreamTunnelPair(sourceDrawerID: "c", targetDrawerID: "d")])
            #expect(await sink.writes == [[DreamTunnelPair(sourceDrawerID: "c", targetDrawerID: "d")]])
            #expect(report.suppressedDuplicates == 1)
        }
    }

    @Test func alphaTombstonedDeclaredTunnelDoesNotSuppressPair() async throws {
        try await withSharedIntellectusLock {
            let reader = AlphaReader(
                traces: [trace("a"), trace("b")],
                windows: [["a", "b"], ["a", "b"], ["a", "b"]],
                existing: [tunnel(tombstonedAt: testTime)]
            )
            let sink = AlphaSink()
            let daemon = NeuronKit.dreamingDaemon(reader: reader, sink: sink, policyStore: InMemoryDreamingPolicyStore())
            let report = try await daemon.triggerDreamingCycle(now: testTime, sessionID: "tombstoned-declared")
            #expect(report.dreamedTunnelPairs == [DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")])
            #expect(await sink.writes == [[DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")]])
            #expect(report.suppressedDuplicates == 0)
        }
    }

    @Test func alphaRetiredDreamedTunnelDoesNotSuppressPair() async throws {
        try await withSharedIntellectusLock {
            let reader = AlphaReader(
                traces: [trace("a"), trace("b")],
                windows: [["a", "b"], ["a", "b"], ["a", "b"]],
                existing: [tunnel().withDreamedProvenance().withRetired()]
            )
            let sink = AlphaSink()
            let daemon = NeuronKit.dreamingDaemon(reader: reader, sink: sink, policyStore: InMemoryDreamingPolicyStore())
            let report = try await daemon.triggerDreamingCycle(now: testTime, sessionID: "retired-dreamed")
            #expect(report.dreamedTunnelPairs == [DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")])
            #expect(await sink.writes == [[DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")]])
            #expect(report.suppressedDuplicates == 0)
        }
    }

    @Test func omegaRetiredDreamedTunnelPairIsResentByLaterGatedCoRecall() async throws {
        try await withSharedIntellectusLock {
            let dreamed = tunnel().withDreamedProvenance()
            let reader = AlphaReader(traces: [], windows: [], active: [dreamed])
            let sink = AlphaSink()
            let daemon = NeuronKit.dreamingDaemon(reader: reader, sink: sink, policyStore: InMemoryDreamingPolicyStore())
            _ = try await daemon.runOmegaCycle(now: testTime)
            #expect(await sink.retired == ["T1"])
            await reader.afterRetirement(dreamed.withRetired())
            let report = try await daemon.triggerDreamingCycle(now: testTime.addingTimeInterval(60), sessionID: "revive")
            #expect(report.dreamedTunnelPairs == [DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")])
            #expect(await sink.writes == [[DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")]])
        }
    }
}
