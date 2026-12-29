import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

private actor LastSeenReader: DreamingSubstrateReader {
    let traces: [RecallTraceItem]
    let windows: [[String]]
    init(traces: [RecallTraceItem] = [], windows: [[String]] = []) {
        self.traces = traces
        self.windows = windows
    }
    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] { traces }
    func drainDreamingWindow() async throws -> [[String]] { windows }
    func existingTunnels() async throws -> [Tunnel] { [] }
}

private actor LastSeenSink: DreamingProposalSink {
    func propose(_ frame: ProposeFrame, now: Date) async throws {}
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
    func pruneRecallTraces(olderThan: Date) async throws -> Int { 0 }
}

private func restoredLastSeenDaemon(_ state: DreamingDaemonState, reader: LastSeenReader = LastSeenReader()) async throws -> DreamingDaemon {
    let store = InMemoryDreamingPolicyStore()
    try await store.saveDaemonState(state)
    let daemon = DreamingDaemon(reader: reader, sink: LastSeenSink(),
                                rewardSource: RecallTraceRewardSource(), policyStore: store)
    try await daemon.loadPersistedPolicy()
    return daemon
}

@Suite struct DreamingBetaLastSeenTests {
    @Test func unseenPastWindowDroppedFromBothMaps() async throws {
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["drawer-a|drawer-b": 0.3], cycleCount: 0,
            coRecallCounts: ["drawer-a|drawer-b": 1]))
        let t0 = Date(timeIntervalSince1970: 1_750_000_000)
        _ = try await daemon.runBetaCycle(now: t0)
        _ = try await daemon.runBetaCycle(now: t0.addingTimeInterval(2_592_000))
        let state = await daemon.currentDaemonState_testOnly()
        #expect(state.consolidated["drawer-a|drawer-b"] == nil)
        #expect(state.coRecallCounts["drawer-a|drawer-b"] == nil)
        #expect(state.lastCoRecalledAt["drawer-a|drawer-b"] == nil)
    }

    @Test func restoredEntriesPrunedOneWindowAfterFirstCycle() async throws {
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["drawer-c|drawer-d": 0.3], cycleCount: 0,
            coRecallCounts: ["drawer-c|drawer-d": 1]))
        let t0 = Date(timeIntervalSince1970: 1_750_000_000)
        _ = try await daemon.runBetaCycle(now: t0)
        let first = await daemon.currentDaemonState_testOnly()
        #expect(first.consolidated["drawer-c|drawer-d"] == 0.3)
        #expect(first.coRecallCounts["drawer-c|drawer-d"] == 1)
        _ = try await daemon.runBetaCycle(now: t0.addingTimeInterval(2_592_000))
        let second = await daemon.currentDaemonState_testOnly()
        #expect(second.consolidated["drawer-c|drawer-d"] == nil)
        #expect(second.coRecallCounts["drawer-c|drawer-d"] == nil)
        #expect(second.lastCoRecalledAt["drawer-c|drawer-d"] == nil)
    }

    @Test func seenWithinWindowKept() async throws {
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["a|b": 0.3], cycleCount: 0, coRecallCounts: ["a|b": 1],
            lastCoRecalledAt: ["a|b": Date(timeIntervalSince1970: 1_749_999_900)]))
        _ = try await daemon.runBetaCycle(now: Date(timeIntervalSince1970: 1_750_000_000))
        let state = await daemon.currentDaemonState_testOnly()
        #expect(state.consolidated == ["a|b": 0.3])
        #expect(state.coRecallCounts == ["a|b": 1])
        #expect(state.lastCoRecalledAt == ["a|b": Date(timeIntervalSince1970: 1_749_999_900)])
    }

    @Test func entryExactlyWindowOldKept() async throws {
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["a|b": 0.3], cycleCount: 0, coRecallCounts: ["a|b": 1],
            lastCoRecalledAt: ["a|b": Date(timeIntervalSince1970: 1_748_790_400)]))
        _ = try await daemon.runBetaCycle(now: Date(timeIntervalSince1970: 1_750_000_000))
        let state = await daemon.currentDaemonState_testOnly()
        #expect(state.consolidated == ["a|b": 0.3])
        #expect(state.coRecallCounts == ["a|b": 1])
        #expect(state.lastCoRecalledAt == ["a|b": Date(timeIntervalSince1970: 1_748_790_400)])
    }

    @Test func confidentPairKeptThoughUnseen() async throws {
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["a|b": 0.7], cycleCount: 0, coRecallCounts: ["a|b": 3],
            lastCoRecalledAt: ["a|b": Date(timeIntervalSince1970: 1_748_790_399)]))
        _ = try await daemon.runBetaCycle(now: Date(timeIntervalSince1970: 1_750_000_000))
        let state = await daemon.currentDaemonState_testOnly()
        #expect(state.consolidated == ["a|b": 0.7])
        #expect(state.coRecallCounts == ["a|b": 3])
        #expect(state.lastCoRecalledAt == ["a|b": Date(timeIntervalSince1970: 1_748_790_399)])
    }

    @Test func highConfidenceBelowMinAttemptsDropped() async throws {
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["a|b": 0.9], cycleCount: 0, coRecallCounts: ["a|b": 2],
            lastCoRecalledAt: ["a|b": Date(timeIntervalSince1970: 1_748_790_399)]))
        _ = try await daemon.runBetaCycle(now: Date(timeIntervalSince1970: 1_750_000_000))
        let state = await daemon.currentDaemonState_testOnly()
        #expect(state.consolidated.isEmpty)
        #expect(state.coRecallCounts.isEmpty)
        #expect(state.lastCoRecalledAt.isEmpty)
    }

    @Test func firstBetaAfterLoadDropsNothingAndStamps() async throws {
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["a|b": 0.3, "c|d": 0.4], cycleCount: 0,
            coRecallCounts: ["a|b": 1, "c|d": 2],
            lastCoRecalledAt: ["c|d": Date(timeIntervalSince1970: 1_749_999_999)]))
        _ = try await daemon.runBetaCycle(now: Date(timeIntervalSince1970: 1_750_000_000))
        let state = await daemon.currentDaemonState_testOnly()
        #expect(state.consolidated == ["a|b": 0.3, "c|d": 0.4])
        #expect(state.coRecallCounts == ["a|b": 1, "c|d": 2])
        #expect(state.lastCoRecalledAt == ["a|b": Date(timeIntervalSince1970: 1_750_000_000),
                                            "c|d": Date(timeIntervalSince1970: 1_749_999_999)])
    }

    @Test func alphaCoRecallStampsPairTime() async throws {
        let now = Date(timeIntervalSince1970: 1_750_000_000)
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["c|d": 0.3, "e|f": 0.4], cycleCount: 0,
            coRecallCounts: ["g|h": 1],
            lastCoRecalledAt: ["e|f": Date(timeIntervalSince1970: 1_749_999_999)]),
            reader: LastSeenReader(windows: [["b", "a"]]))
        _ = try await daemon.triggerDreamingCycle(now: now, sessionID: "test")
        let state = await daemon.currentDaemonState_testOnly()
        #expect(state.coRecallCounts["a|b"] == 1)
        #expect(state.lastCoRecalledAt["a|b"] == now)
        #expect(state.lastCoRecalledAt["c|d"] == now)
        #expect(state.lastCoRecalledAt["g|h"] == now)
        #expect(state.lastCoRecalledAt["e|f"] == Date(timeIntervalSince1970: 1_749_999_999))
    }

    @Test func thetaCoRecallStampsPairTime() async throws {
        let now = Date(timeIntervalSince1970: 1_750_000_000)
        let traces = ["c", "b", "a"].map {
            RecallTraceItem(target: $0, recalledAt: now, operationalBitmap: RecallTraceItem.flagUsed)
        }
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["d|e": 0.3], cycleCount: 0, coRecallCounts: ["f|g": 1]),
            reader: LastSeenReader(traces: traces))
        _ = try await daemon.runThetaCycle(now: now)
        let state = await daemon.currentDaemonState_testOnly()
        #expect(state.coRecallCounts["a|b"] == 1)
        #expect(state.coRecallCounts["a|c"] == 1)
        #expect(state.coRecallCounts["b|c"] == 1)
        #expect(state.lastCoRecalledAt["a|b"] == now)
        #expect(state.lastCoRecalledAt["a|c"] == now)
        #expect(state.lastCoRecalledAt["b|c"] == now)
        #expect(state.lastCoRecalledAt["d|e"] == now)
        #expect(state.lastCoRecalledAt["f|g"] == now)
    }

    @Test func lastSeenRoundTripsThroughState() async throws {
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["a|b": 0.3], cycleCount: 0, coRecallCounts: ["a|b": 1],
            lastCoRecalledAt: ["a|b": Date(timeIntervalSince1970: 1_749_999_999)]))
        let state = await daemon.currentDaemonState_testOnly()
        let decoded = try JSONDecoder().decode(DreamingDaemonState.self, from: JSONEncoder().encode(state))
        #expect(decoded.lastCoRecalledAt == ["a|b": Date(timeIntervalSince1970: 1_749_999_999)])
        #expect(decoded.consolidated == ["a|b": 0.3])
        #expect(decoded.coRecallCounts == ["a|b": 1])
    }

    @Test func registerDreamingPolicyCarriesWindow() async throws {
        let store = InMemoryDreamingPolicyStore()
        let daemon = DreamingDaemon(reader: LastSeenReader(), sink: LastSeenSink(),
                                    rewardSource: RecallTraceRewardSource(), policyStore: store)
        try await daemon.registerDreamingPolicy(betaPruneWindowSeconds: 1234)
        #expect(await daemon.currentPolicy().betaPruneWindowSeconds == 1234)
        #expect(try await store.loadPolicy()?.betaPruneWindowSeconds == 1234)
    }

    @Test func betaRemovesTimestampsForFloorAndOrphanPruning() async throws {
        let now = Date(timeIntervalSince1970: 1_750_000_000)
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["a|b": 0.005, "c|d": 0.3], cycleCount: 0,
            coRecallCounts: ["a|b": 2, "c|d": 1, "e|f": 1],
            lastCoRecalledAt: ["a|b": now, "c|d": now, "e|f": now, "g|h": now]))
        _ = try await daemon.runBetaCycle(now: now)
        let state = await daemon.currentDaemonState_testOnly()
        #expect(state.consolidated == ["c|d": 0.3])
        #expect(state.coRecallCounts == ["c|d": 1])
        #expect(state.lastCoRecalledAt == ["c|d": now])
    }

    @Test func betaUsesRegisteredWindow() async throws {
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
            consolidated: ["a|b": 0.3, "c|d": 0.3], cycleCount: 0,
            coRecallCounts: ["a|b": 1, "c|d": 1],
            lastCoRecalledAt: ["a|b": Date(timeIntervalSince1970: 89),
                               "c|d": Date(timeIntervalSince1970: 90)]))
        try await daemon.registerDreamingPolicy(betaPruneWindowSeconds: 10)
        _ = try await daemon.runBetaCycle(now: Date(timeIntervalSince1970: 100))
        let state = await daemon.currentDaemonState_testOnly()
        #expect(state.consolidated == ["c|d": 0.3])
        #expect(state.coRecallCounts == ["c|d": 1])
        #expect(state.lastCoRecalledAt == ["c|d": Date(timeIntervalSince1970: 90)])
    }

    @Test func bumpCoRecallUsesCanonicalKeyAndLatestTime() async throws {
        let daemon = try await restoredLastSeenDaemon(DreamingDaemonState(
            lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1, consolidated: [:], cycleCount: 0))
        await daemon.bumpCoRecall("b", "a", at: Date(timeIntervalSince1970: 1_749_999_999))
        await daemon.bumpCoRecall("a", "b", at: Date(timeIntervalSince1970: 1_750_000_000))
        let state = await daemon.currentDaemonState_testOnly()
        #expect(state.coRecallCounts == ["a|b": 2])
        #expect(state.lastCoRecalledAt == ["a|b": Date(timeIntervalSince1970: 1_750_000_000)])
    }
}
