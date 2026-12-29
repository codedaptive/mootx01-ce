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

    // CR-1: increment semantics — N bumps of the same pair → count N;
    // absent pair returns 0.
    @Test("CR-1: bump increments count; absent pair returns 0")
    func cr1_bumpIncrements() async {
        let store = InMemoryDreamingPolicyStore()
        let daemon = makeDaemon(store: store)
        let a = "drawer-alpha"
        let b = "drawer-beta"

        await #expect(daemon.coRecallCount(a, b) == 0, "absent pair must return 0")
        await daemon.bumpCoRecall(a, b, at: Date(timeIntervalSince1970: 0))
        await #expect(daemon.coRecallCount(a, b) == 1)
        await daemon.bumpCoRecall(a, b, at: Date(timeIntervalSince1970: 0))
        await #expect(daemon.coRecallCount(a, b) == 2)
        await daemon.bumpCoRecall(a, b, at: Date(timeIntervalSince1970: 0))
        await #expect(daemon.coRecallCount(a, b) == 3)
    }

    // CR-2: canonical key order-independence — bump(a, b) is readable as
    // coRecallCount(b, a); the canonical key is the same regardless of
    // endpoint order.
    @Test("CR-2: co-recall count is order-independent")
    func cr2_orderIndependentKey() async {
        let store = InMemoryDreamingPolicyStore()
        let daemon = makeDaemon(store: store)

        await daemon.bumpCoRecall("alpha", "beta", at: Date(timeIntervalSince1970: 0))
        await #expect(daemon.coRecallCount("beta", "alpha") == 1)
        await daemon.bumpCoRecall("beta", "alpha", at: Date(timeIntervalSince1970: 0))
        await #expect(daemon.coRecallCount("alpha", "beta") == 2)
    }

    // CR-3: distinct pairs are independent — bumping (a, b) does not
    // affect (a, c) or any other pair.
    @Test("CR-3: distinct pairs are independent")
    func cr3_distinctPairsAreIndependent() async {
        let store = InMemoryDreamingPolicyStore()
        let daemon = makeDaemon(store: store)

        await daemon.bumpCoRecall("x", "y", at: Date(timeIntervalSince1970: 0))
        await daemon.bumpCoRecall("x", "y", at: Date(timeIntervalSince1970: 0))
        await daemon.bumpCoRecall("x", "z", at: Date(timeIntervalSince1970: 0))

        await #expect(daemon.coRecallCount("x", "y") == 2)
        await #expect(daemon.coRecallCount("x", "z") == 1)
        await #expect(daemon.coRecallCount("y", "z") == 0, "unseen pair returns 0")
    }

    // CR-5: key format: the canonical key from bumpCoRecall / coRecallCount
    // must match DreamingDecision.candidateKey exactly ("min|max" lexicographic).
    // Asserting the literal string makes format drift detectable.
    @Test("CR-5: key format matches DreamingDecision.candidateKey — 'min|max' lexicographic")
    func cr5_keyFormatMatchesCandidateKey() async {
        let store = InMemoryDreamingPolicyStore()
        let daemon = makeDaemon(store: store)

        // "alpha" < "omega" → canonical key is "alpha|omega".
        let expectedKey = DreamingDecision.candidateKey("omega", "alpha")
        #expect(expectedKey == "alpha|omega", "candidateKey must produce 'min|max'")

        await daemon.bumpCoRecall("omega", "alpha", at: Date(timeIntervalSince1970: 0))
        let snapshot = await daemon.currentDaemonState_testOnly()
        #expect(snapshot.coRecallCounts["alpha|omega"] == 1,
            "state must store the count under the canonical key 'alpha|omega'")
        #expect(snapshot.coRecallCounts.count == 1, "exactly one entry in the map")
    }
}
