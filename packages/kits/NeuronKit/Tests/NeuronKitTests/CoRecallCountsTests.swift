// CoRecallCountsTests.swift
//
// Tests for the per-pair co-recall counts store on DreamingDaemon
// (NEURONKIT_SPEC § 12.4). The store tracks how many distinct recall
// events have paired (a, b). The drain stage bumps it; the decide stage reads it for
// the minAttempts gate. This module owns the store and its persistence.

import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

// Minimal fakes — same shape as the other DreamingDaemon test files.

private actor FakeReader: DreamingSubstrateReader {
    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] { [] }
    func drainDreamingWindow() async throws -> [[String]] { [] }
    func existingTunnels() async throws -> [Tunnel] { [] }
}

private actor FakeSink: DreamingProposalSink {
    func propose(_ frame: ProposeFrame, now: Date) async throws {}
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
    @discardableResult
    func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int { 0 }
}

private actor InMemoryStoreWithState: DreamingPolicyStore {
    private var storedState: DreamingDaemonState?

    func loadPolicy() async throws -> DreamingPolicy? { nil }
    func savePolicy(_ policy: DreamingPolicy) async throws {}
    func loadBandit() async throws -> SolverBandit? { nil }
    func saveBandit(_ bandit: SolverBandit) async throws {}
    func loadDaemonState() async throws -> DreamingDaemonState? { storedState }
    func saveDaemonState(_ state: DreamingDaemonState) async throws { storedState = state }
}

/// Build a daemon with the given policy store. Growth probe is nil (auto-reindex
/// disabled) so the tests are purely about co-recall mechanics.
private func makeDaemon(store: some DreamingPolicyStore) -> DreamingDaemon {
    DreamingDaemon(
        reader: FakeReader(),
        sink: FakeSink(),
        policyStore: store
    )
}

@Suite("DreamingDaemon — co-recall counts (NEURONKIT_SPEC § 12.4)")
struct CoRecallCountsTests {

    // CR-4 (anti-inert / persistence round-trip): bump several pairs to
    // distinct counts → snapshot via currentDaemonState (which the governor
    // persists) → loadPersistedPolicy on a fresh daemon from the same store
    // → assert every coRecallCount is preserved exactly.
    //
    // This test fails if the field was added to the daemon but NOT threaded
    // through currentDaemonState() / loadPersistedPolicy().
    @Test("CR-4: co-recall counts survive a daemon state snapshot/restore cycle")
    func cr4_persistenceRoundTrip() async throws {
        let store = InMemoryStoreWithState()
        let original = makeDaemon(store: store)

        await original.bumpCoRecall("a", "b", at: Date(timeIntervalSince1970: 0)) // → 1
        await original.bumpCoRecall("a", "b", at: Date(timeIntervalSince1970: 0)) // → 2
        await original.bumpCoRecall("a", "b", at: Date(timeIntervalSince1970: 0)) // → 3
        await original.bumpCoRecall("c", "d", at: Date(timeIntervalSince1970: 0)) // → 1
        await original.bumpCoRecall("d", "c", at: Date(timeIntervalSince1970: 0)) // → 2 (same canonical key "c|d")
        await original.bumpCoRecall("m", "z", at: Date(timeIntervalSince1970: 0)) // → 1

        // Persist the snapshot directly instead of running a full cycle;
        // runCycle normally persists it via saveDaemonState.
        let snapshot = await original.currentDaemonState_testOnly()
        try await store.saveDaemonState(snapshot)

        // A fresh daemon over the SAME store (the "restart").
        let restored = makeDaemon(store: store)
        try await restored.loadPersistedPolicy()

        await #expect(restored.coRecallCount("a", "b") == 3, "a|b must be 3 after restore")
        await #expect(restored.coRecallCount("c", "d") == 2, "c|d must be 2 after restore")
        await #expect(restored.coRecallCount("m", "z") == 1, "m|z must be 1 after restore")
        await #expect(restored.coRecallCount("x", "y") == 0, "unseen pair is 0 after restore")
    }

    // CR-6: forward-compat decode. Persisted DreamingDaemonState written
    // before coRecallCounts existed must still decode, with the missing key
    // defaulting to an empty map rather than throwing keyNotFound and
    // discarding the rest of the daemon state on a version upgrade. Without
    // the custom init(from:) the synthesized decoder would reject this JSON
    // (the `= [:]` init default does NOT apply to decoding).
    @Test("CR-6: pre-T7 persisted state decodes with empty coRecallCounts")
    func cr6_preT7StateDecodesWithEmptyCounts() throws {
        // A DreamingDaemonState JSON with NO coRecallCounts key (the pre-field
        // shape). lastTickAt omitted too (optional → nil).
        let preT7 = """
        {
            "proposedKeys": ["alpha|beta"],
            "lastReindexVocab": -1,
            "consolidated": {"alpha|beta": 0.8},
            "cycleCount": 4
        }
        """
        let data = Data(preT7.utf8)
        let state = try JSONDecoder().decode(DreamingDaemonState.self, from: data)
        #expect(state.coRecallCounts.isEmpty, "missing coRecallCounts defaults to empty")
        // The pre-existing fields survive intact.
        #expect(state.cycleCount == 4)
        #expect(state.consolidated["alpha|beta"] == 0.8)
        #expect(state.proposedKeys == ["alpha|beta"])
        #expect(state.lastTickAt == nil)
    }
}
