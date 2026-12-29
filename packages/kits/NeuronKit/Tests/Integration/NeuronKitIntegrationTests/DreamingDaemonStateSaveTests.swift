import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

private actor SaveCountingStore: DreamingPolicyStore {
    var state: DreamingDaemonState?
    var writes: [DreamingDaemonState] = []
    init(state: DreamingDaemonState? = nil) { self.state = state }
    func loadPolicy() async throws -> DreamingPolicy? { nil }
    func savePolicy(_ policy: DreamingPolicy) async throws {}
    func loadDaemonState() async throws -> DreamingDaemonState? { state }
    func saveDaemonState(_ state: DreamingDaemonState) async throws {
        writes.append(state)
        self.state = state
    }
}

private actor EmptySaveReader: DreamingSubstrateReader {
    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] { [] }
    func drainDreamingWindow() async throws -> [[String]] { [] }
    func existingTunnels() async throws -> [Tunnel] { [] }
    func dreamedActiveTunnels() async throws -> [Tunnel] { [] }
}

private actor EmptySaveSink: DreamingProposalSink {
    func propose(_ frame: ProposeFrame, now: Date) async throws {}
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
    func pruneRecallTraces(olderThan: Date) async throws -> Int { 0 }
}

@Suite struct DreamingDaemonStateSaveTests {
    private let now = Date(timeIntervalSince1970: 1_800_000_000)

    private func makeDaemon(_ store: SaveCountingStore) -> DreamingDaemon {
        DreamingDaemon(reader: EmptySaveReader(), sink: EmptySaveSink(), policyStore: store)
    }

    @Test func thetaNoDataSavesOnce() async throws {
        let store = SaveCountingStore()
        let daemon = makeDaemon(store)
        _ = try await daemon.runThetaCycle(now: now)
        #expect(await store.writes.count == 1)
    }

    @Test func restoredStateDoesNotHideChangedBetaState() async throws {
        let state = DreamingDaemonState(lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1, consolidated: [:], cycleCount: 0)
        let store = SaveCountingStore(state: state)
        let daemon = makeDaemon(store)
        try await daemon.loadPersistedPolicy()
        _ = try await daemon.runBetaCycle(now: now)
        let writes = await store.writes
        #expect(writes.count == 1)
        #expect(writes.first?.lastBetaRunAt == now)
        #expect(writes.first != state)
    }

    @Test func repeatedNoDataAtSameTimeSavesOnceTotal() async throws {
        let store = SaveCountingStore()
        let daemon = makeDaemon(store)
        _ = try await daemon.runThetaCycle(now: now)
        let first = await daemon.currentDaemonState_testOnly()
        _ = try await daemon.runThetaCycle(now: now)
        let second = await daemon.currentDaemonState_testOnly()
        #expect(first == second)
        #expect(await store.writes.count == 1)
    }
}
