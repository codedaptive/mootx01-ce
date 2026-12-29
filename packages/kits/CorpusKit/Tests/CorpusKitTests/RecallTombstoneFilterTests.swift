// RecallTombstoneFilterTests.swift
//
// Recall half of ruling R-71 (CORPUSKIT_SPEC I-25; the cases here and in
// RecallTombstoneFilterTests+SharedRows.swift are labelled T1, T2, T4 recall half, T5, T6, T7, T8, T9). The float lane is covered by
// CorpusKitWholeRecordDenseTests/FloatLaneTombstoneFilterTests.swift.
//
// Rule under test. `removeContent(id:now:)` leaves a tombstone: the content's BM25
// postings are deleted, and its vector rows are deleted except in a representation
// family that another consumer also claims (the engine never deletes rows that may
// serve another claimant). A tombstoned ID must still never come back from recall
// or bm25TopK, whichever family holds its rows. When the last foreign claim on that
// family is released, the next reconcile deletes the rows.
//
// Fixture.
// - A standalone engine over two slots. Slot 0 is the trainable Random Indexing
//   provider; slot 1 is the stateless deterministic provider.
// - The foreign consumer claims slot 0's representation (the provider instance's own
//   modelID and modelVersion) in lanes 0 and 1, after the engine has registered its
//   own claims.
// - Why slot 0: recall answers from slot 0. The deterministic provider opts out of
//   the float lane (`FloatLaneOutcome` documents this for `.deterministic`), so only
//   the random-indexing family can return a removed ID through the float lane.
//   A claim on the deterministic family alone gives the float lane no removed ID to
//   return, so the float tests could not be red.
// - Documents: a = "quick brown fox jumps", b = "quick brown fox sleeps",
//   c = "slow green turtle". Each fixture stores the documents, then runs `reindex(now:)`, as
//   `indexedFixture` in PhysicalRemovalRebuildTests does, so the trainable slot has
//   published before a test removes anything.
// - Every date is the fixed `now`; no test reads `Date()`.

import CorpusKitTestSupport
import Testing
import Foundation
import PersistenceKit
import SynapseKit
import CorpusKitProviders
import CorpusKit

@Suite("RecallTombstoneFilter", .serialized, .scratchDirectory)
struct RecallTombstoneFilterTests {

    /// T1. A removed document keeps its trainable-slot rows because the foreign consumer
    /// claims them. Recall must still not return it.
    @Test("recall does not return removed content whose rows survive in a shared family")
    func recallExcludesRemovedContentInSharedFamily() async throws {
        let fixture = try await Self.makeFixture(Array(Self.abcDocs.prefix(2)))
        try await Self.registerForeignClaims(fixture)

        let before = try await Self.riRows(Self.idA, fixture)
        for lane in Self.claimedLanes {
            try #require(before.contains { $0.vectorIndex == lane },
                         "precondition: \(Self.idA) has a random-indexing lane-\(lane) row before removal")
        }

        try await fixture.engine.removeContent(id: Self.idA, now: Self.now)
        let tombstone = try await Self.indexState(Self.idA, fixture)
        try #require(tombstone?.isRemoved == true,
                     "precondition: removeContent leaves \(Self.idA) tombstoned")

        let hits = try await fixture.engine.recall(Self.queryText, limit: 10, now: Self.now).map(\.id)
        #expect(!hits.contains(Self.idA),
                "recall returns tombstoned \(Self.idA) whose rows survive in a shared family: \(hits)")
    }

    /// T2 (GUARD). The same fixture after the same removal still returns the survivor.
    @Test("recall keeps returning the surviving content after a removal with a shared family")
    func recallKeepsSurvivingContent() async throws {
        let fixture = try await Self.makeFixture(Array(Self.abcDocs.prefix(2)))
        try await Self.registerForeignClaims(fixture)
        try await fixture.engine.removeContent(id: Self.idA, now: Self.now)

        let hits = try await fixture.engine.recall(Self.queryText, limit: 10, now: Self.now).map(\.id)
        #expect(hits.contains(Self.idB), "recall dropped the surviving \(Self.idB): \(hits)")
    }

    /// T4, recall half. Thirty-three removed documents match the query exactly and
    /// exceed the first 32-candidate pool. The live document shares no query term,
    /// so recall with limit 1 returns it only after widening past the removed ids.
    @Test("recall with limit 1 returns the live id when removed ids outnumber the pool")
    func recallLimitOneReturnsLiveContent() async throws {
        let fixture = try await Self.makeFixture(crowdDocs())
        try await Self.registerForeignClaims(fixture)
        for index in 0..<Self.crowdCount {
            try await fixture.engine.removeContent(id: crowdID(index), now: Self.now)
        }

        let survivors = try await Self.riRows(crowdID(0), fixture)
        try #require(!survivors.isEmpty,
                     "precondition: removed \(crowdID(0)) keeps its shared-family rows")

        let hits = try await fixture.engine.recall(Self.queryText, limit: 1, now: Self.now).map(\.id)
        #expect(hits == [Self.liveID], "recall(limit 1) returned \(hits); expected only \(Self.liveID)")
    }

    /// T5 (GUARD). BM25 postings are deleted on removal, so the keyword lane already
    /// omits the tombstone. The filter must keep it that way and still return the survivor.
    @Test("bm25TopK does not return removed content and keeps the survivor")
    func bm25ExcludesRemovedContent() async throws {
        let fixture = try await Self.makeFixture(Self.abcDocs)
        try await Self.registerForeignClaims(fixture)
        try await fixture.engine.removeContent(id: Self.idA, now: Self.now)

        let hits = try await fixture.engine.bm25TopK(query: Self.queryText, limit: 10).map(\.id)
        #expect(!hits.contains(Self.idA), "bm25TopK returns tombstoned \(Self.idA): \(hits)")
        #expect(hits.contains(Self.idB), "bm25TopK dropped the surviving \(Self.idB): \(hits)")
    }

}
