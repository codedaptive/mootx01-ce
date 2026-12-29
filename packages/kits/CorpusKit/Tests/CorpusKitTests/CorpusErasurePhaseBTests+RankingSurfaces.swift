// Past 150 lines: the seven S-251 cases (covered chunks leave every ranking surface before the limit); one spec item's tests.

import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasurePhaseBTests {
    // MARK: S-251: covered chunks leave every ranking surface before the limit

    /// After an inbound erasure (the seam alone, no cleanup run), keyword
    /// and hybrid recall never return a chunk of S.
    /// No Rust twin by name: covered by `s251_covered_chunks_leave_recall_ranking_after_inbound_erasure`.
    @Test func s251CoveredChunksLeaveKeywordAndRecallRankingAfterInboundErasure() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let sender = try await makeDevice("s251-rank-sender", prefix: "corpus-erasure-phase-b-")
            let receiver = try await makeDevice("s251-rank-receiver", prefix: "corpus-erasure-phase-b-")
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await receiver.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            let beforeSources = try await keywordSources(receiver.corpus, "glaciers")
            try #require(beforeSources.contains(sourceS), "precondition: S is keyword-ranked before the erasure")

            try await sender.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await shipErasures(from: sender, to: receiver)

            let keywordAfter = try await keywordSources(receiver.corpus, "glaciers")
            #expect(!keywordAfter.contains(sourceS), "a covered S chunk is still keyword-ranked after the erasure")
            let hits = try await recallHits(receiver.corpus, "glaciers")
            #expect(!hits.contains { $0.chunk.sourceID == sourceS }, "a covered S chunk is still recalled")
        }
    }

    /// Pre-limit: twelve covered S chunks outrank one valid T chunk. With the
    /// limit at 1 the reader drops the covered hits first and returns T.
    @Test func s251CoveredHitsDoNotUseUpTheLimit() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let sender = try await makeDevice("s251-limit-sender", prefix: "corpus-erasure-phase-b-")
            let receiver = try await makeDevice("s251-limit-receiver", prefix: "corpus-erasure-phase-b-")
            for k in 0..<12 {
                try await receiver.corpus.ingest(
                    "Glacier glacier glacier survey number \(k) of the valley.",
                    sourceID: sourceS, now: tIngest)
            }
            try await receiver.corpus.ingest("Glacier tours leave the valley at dawn.",
                                             sourceID: sourceT, now: tIngest)
            let top = try await receiver.corpus.bm25TopKBySource(query: "glacier", limit: 1)
            try #require(top.first?.sourceID == sourceS, "precondition: a covered S chunk ranks first")

            try await sender.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await shipErasures(from: sender, to: receiver)

            let limited = try await receiver.corpus.bm25TopKBySource(query: "glacier", limit: 1)
            let limitedSources = limited.map { $0.sourceID }
            #expect(limitedSources == [sourceT], "the limit was spent on covered hits: \(limitedSources)")
        }
    }

    /// The reader check survives a reopen: after the erasure and a restart,
    /// with no cleanup run in between, no keyword hit is a chunk of S.
    @Test func s251CoveredChunksStayDroppedAfterReopen() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let sender = try await makeDevice("s251-reopen-sender", prefix: "corpus-erasure-phase-b-")
            let receiver = try await makeDevice("s251-reopen-receiver", prefix: "corpus-erasure-phase-b-")
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await sender.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await shipErasures(from: sender, to: receiver)

            let reopened = try await reopen(receiver)
            let sources = try await keywordSources(reopened.corpus, "glaciers")
            #expect(!sources.contains(sourceS), "a covered S chunk is keyword-ranked after a reopen")
        }
    }

    /// A reindex after the erasure never embeds a covered chunk: no recall
    /// hit is a chunk of S afterwards.
    @Test func s251ReindexNeverEmbedsACoveredChunk() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let sender = try await makeDevice("s251-reindex-sender", prefix: "corpus-erasure-phase-b-")
            let receiver = try await makeDevice("s251-reindex-receiver", prefix: "corpus-erasure-phase-b-")
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let before = try await recallHits(receiver.corpus, "glaciers")
            try #require(before.contains { $0.chunk.sourceID == sourceS },
                         "precondition: S is recalled before the erasure")

            try await sender.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await shipErasures(from: sender, to: receiver)
            try await receiver.corpus.reindex(now: tReingest)

            let hits = try await recallHits(receiver.corpus, "glaciers")
            #expect(!hits.contains { $0.chunk.sourceID == sourceS }, "a covered S chunk is recalled after a reindex")
        }
    }

    /// GUARD. A later re-add of S after the erasure is visible, and the unaffected
    /// source T stays retrievable (S-251: the source is never marked removed).
    /// No Rust twin by name: covered by `guard_a_later_readd_stays_visible_after_the_erasure`.
    @Test func s251LaterReAddAndUnaffectedSourceStayRetrievable() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let sender = try await makeDevice("s251-readd-sender", prefix: "corpus-erasure-phase-b-")
            let receiver = try await makeDevice("s251-readd-receiver", prefix: "corpus-erasure-phase-b-")
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await receiver.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            try await sender.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await shipErasures(from: sender, to: receiver)

            try await receiver.corpus.ingest(textSReingested, sourceID: sourceS, now: tReingest)
            let lighthouse = try await keywordSources(receiver.corpus, "lighthouse")
            #expect(lighthouse.contains(sourceS), "the later re-add of S is not retrievable")
            let orchard = try await keywordSources(receiver.corpus, "orchard")
            #expect(orchard.contains(sourceT), "the unaffected source T is not retrievable")
        }
    }

    /// GUARD. Receiving an erasure never writes a removed_sources row: the
    /// erasure is not a wholesale removal of the source.
    /// No Rust twin: no Rust test checks `removed_sources` after receiving an erasure.
    @Test func s251ReceivingAnErasureNeverMarksTheSourceRemoved() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let sender = try await makeDevice("s251-removed-sender", prefix: "corpus-erasure-phase-b-")
            let receiver = try await makeDevice("s251-removed-receiver", prefix: "corpus-erasure-phase-b-")
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await receiver.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            try await sender.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await shipErasures(from: sender, to: receiver)

            let removed = try await receiver.storage.rowStore.query(
                table: "removed_sources", where: nil, orderBy: [], limit: nil, offset: nil)
            #expect(removed.isEmpty, "the erasure wrote \(removed.count) removed_sources row(s)")
            let orchard = try await keywordSources(receiver.corpus, "orchard")
            #expect(orchard.contains(sourceT), "the unaffected source T is not retrievable after the erasure")
        }
    }

    /// Fail closed: a held erasure row whose stamp cannot be read makes the
    /// check fail, so the keyword read throws. It never returns a covered S hit.
    @Test func s251FailedCheckFailsClosedAndReturnsNoCoveredHit() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let receiver = try await makeDevice("s251-failclosed", prefix: "corpus-erasure-phase-b-")
            try await receiver.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let before = try await keywordSources(receiver.corpus, "glaciers")
            try #require(before.contains(sourceS), "precondition: S is keyword-ranked before the corrupt row")

            var corrupt = erasureValues(id: Self.legacyErasureKey, source: sourceS,
                                        stamp: HLC(physicalTime: 0, logicalCount: 0, nodeID: 1))
            corrupt["physical_time"] = .text("unreadable")
            _ = try await receiver.storage.rowStore.upsert(
                table: CorpusErasureStore.tableName, values: corrupt, conflictColumns: ["id"])

            let (value, error) = await outcome {
                try await receiver.corpus.bm25TopKBySource(query: "glaciers", limit: 20)
            }
            if case .backendUnavailable? = error as? StorageError {
            } else {
                Issue.record("an unreadable erasure stamp must throw StorageError.backendUnavailable; got \(String(describing: error))")
            }
            let returnedS = (value ?? []).contains { $0.sourceID == sourceS }
            #expect(!returnedS, "a covered S hit was returned past a failed check")
        }
    }
}
