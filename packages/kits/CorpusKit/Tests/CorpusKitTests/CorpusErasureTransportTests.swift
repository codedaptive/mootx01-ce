// CorpusErasureTransportTests.swift
//
// Transport gates for S-249, S-250 and S-251 over
// the public Federation engine. Each device is a standalone Corpus on its own SQLite
// estate, enabled on FederationSyncEngine through CorpusKitSync's inbound storage,
// and paired over one shared FederationRelay. A sender's push queues envelopes on
// the relay; the receiver's pull applies its own inbox. No test calls the inbound
// seam directly.
//
// Devices use CorpusKitSync.enable and CorpusKitSync.pull for durable initialization
// and post-pull exact-ID cleanup; all transport still runs through the public engine.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

// MARK: - Suite

@Suite("CorpusErasureTransport", .serialized, .scratchDirectory)
struct CorpusErasureTransportTests {

    /// S-249 over the real engine. A ingests S, erases it and syncs, then re-adds
    /// the identical text under a new identity and syncs again. B must hold the erased
    /// chunk scrubbed before the re-add, and must receive the re-added text under an id
    /// that is not one of the erased ids.
    @Test func transportRepeatedErasureAndReAddReachesTheReceiver() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let relay = FederationRelay()
            let a = try await peer("repeat-a", on: relay)
            let b = try await peer("repeat-b", on: relay)
            try await pair(a, b)

            try await a.device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let ingested = try await waitForMore(a.device, table: "chunks", before: 0)
            #expect(ingested, "A queued the first chunk")
            let originalIDs = try await chunkIDs(a.device, source: sourceS)
            try await sync(a, b)

            try await a.device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let erased = try await waitForMore(a.device, table: CorpusErasureStore.tableName, before: 0)
            #expect(erased, "A queued the erasure")
            try await sync(a, b)
            let liveAfterErasure = try await liveRows(b.device, source: sourceS)
            #expect(liveAfterErasure.isEmpty, "B kept text of the erased chunk")

            let chunksBefore = try await queued(a.device, table: "chunks")
            try await a.device.corpus.ingest(textS, sourceID: sourceS, now: tReingest)
            let readded = try await waitForMore(a.device, table: "chunks", before: chunksBefore)
            #expect(readded, "A queued the re-added chunk")
            try await sync(a, b)

            let received = try await liveRows(b.device, source: sourceS)
            #expect(received.count == 1, "B holds \(received.count) live chunks of S, expected the re-added one")
            let carriesText = received.allSatisfy { text(of: $0) == textS }
            #expect(carriesText, "B does not hold the re-added text")
            let receivedIDs = Set(received.compactMap(rowID))
            #expect(receivedIDs.isDisjoint(with: originalIDs), "the re-added text reused an erased chunk id")
            try await retire(a, b)
        }
    }

    /// S-250 over the real engine. A and B each erase S before they meet. After
    /// the exchange each device holds both erasure facts as rows of their own, and both
    /// fold the same frontier, the later one.
    @Test func transportConcurrentFirstErasuresFoldOnBothDevices() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let relay = FederationRelay()
            let a = try await peer("concurrent-a", on: relay)
            let b = try await peer("concurrent-b", on: relay)
            try await pair(a, b)

            try await a.device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await b.device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await a.device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await b.device.corpus.expunge(sourceID: sourceS, now: tExpungeLater)
            let queuedA = try await waitForMore(a.device, table: CorpusErasureStore.tableName, before: 0)
            let queuedB = try await waitForMore(b.device, table: CorpusErasureStore.tableName, before: 0)
            #expect(queuedA && queuedB, "a device did not queue its erasure")
            try await sync(a, b)
            try await sync(b, a)

            let aRows = try await erasureRows(a.device, source: sourceS)
            let bRows = try await erasureRows(b.device, source: sourceS)
            #expect(aRows.count == 2, "A holds \(aRows.count) erasure rows for S, expected 2 (S-250 item 1)")
            #expect(bRows.count == 2, "B holds \(bRows.count) erasure rows for S, expected 2 (S-250 item 1)")
            let aFold = try await frontier(a.device, source: sourceS)
            let bFold = try await frontier(b.device, source: sourceS)
            #expect(aFold != nil && aFold == bFold, "the two devices fold different frontiers")
            #expect(bFold?.physicalTime == 1_800_000_200_000, "the frontier is not the later erasure")
            try await retire(a, b)
        }
    }

    /// S-250 over the real engine. The later erasure reaches B before the earlier
    /// one: C's erasure is pushed and pulled first, then A's. B must hold both facts and
    /// fold to the later frontier.
    @Test func transportErasureDeliveryReversedFoldsToTheMaximum() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let relay = FederationRelay()
            let a = try await peer("reversed-a", on: relay)
            let b = try await peer("reversed-b", on: relay)
            let c = try await peer("reversed-c", on: relay)
            try await pair(a, b)
            try await pair(c, b)

            try await a.device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await c.device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await a.device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await c.device.corpus.expunge(sourceID: sourceS, now: tExpungeLater)
            let queuedA = try await waitForMore(a.device, table: CorpusErasureStore.tableName, before: 0)
            let queuedC = try await waitForMore(c.device, table: CorpusErasureStore.tableName, before: 0)
            #expect(queuedA && queuedC, "a device did not queue its erasure")
            try await sync(c, b)
            try await sync(a, b)

            let bRows = try await erasureRows(b.device, source: sourceS)
            #expect(bRows.count == 2, "B holds \(bRows.count) erasure rows for S, expected both facts")
            let bFold = try await frontier(b.device, source: sourceS)
            #expect(bFold?.physicalTime == 1_800_000_200_000, "B did not fold to the later erasure")
            try await retire(a, b, c)
        }
    }

    /// GUARD. The relay delivers A's signed erasure envelope a second time, on B's next
    /// pull. B holds one erasure row at A's stamp: a duplicate envelope adds no fact.
    /// The adapter counts its redeliveries,
    /// so the test proves the duplicate arrived before it asserts the outcome.
    @Test func transportErasureDeliveryDuplicateIsANoOp() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let relay = DuplicatingRelay(inner: FederationRelay())
            let a = try await peer("duplicate-a", on: relay)
            let b = try await peer("duplicate-b", on: relay)
            try await pair(a, b)
            relay.arm()

            try await a.device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await a.device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let wasQueued = try await waitForMore(a.device, table: CorpusErasureStore.tableName, before: 0)
            #expect(wasQueued, "A queued the erasure")
            try await sync(a, b)
            _ = try await CorpusKitSync.pull(engine: b.engine, corpus: b.device.corpus)
            #expect(relay.redeliveries > 0, "the relay did not redeliver any envelope")

            let bRows = try await erasureRows(b.device, source: sourceS)
            #expect(bRows.count == 1, "a duplicate envelope added a fact: \(bRows.count) erasure rows")
            let bFold = try await frontier(b.device, source: sourceS)
            #expect(bFold?.physicalTime == 1_800_000_100_000, "B does not keep A's stamp")
            try await retire(a, b)
        }
    }

    /// S-249 and S-251 over the real engine. C holds E1 and ingests S's identical
    /// text between E1 and E2, so the chunk takes E1's frontier name. B then receives E2
    /// before C pushes. C's late chunk arrives covered by E2: stored scrubbed, absent from
    /// keyword and recall rankings. A's later re-add stays live, and the unaffected T
    /// stays live.
    @Test func transportIntermediateLateChunkIsCoveredByTheLaterFrontier() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let relay = FederationRelay()
            let a = try await peer("late-a", on: relay)
            let b = try await peer("late-b", on: relay)
            let c = try await peer("late-c", on: relay)
            try await pair(a, b)
            try await pair(a, c)
            try await pair(c, b)

            try await a.device.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            try await a.device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await a.device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let erasedE1 = try await waitForMore(a.device, table: CorpusErasureStore.tableName, before: 0)
            #expect(erasedE1, "A queued E1")
            let minted = try await frontier(a.device, source: sourceS)
            try #require(minted == HLC(physicalTime: 1_800_000_100_000, logicalCount: 0, nodeID: 1),
                         "precondition: A minted the frontier the fixture names")
            try await sync(a, c)

            try await c.device.corpus.ingest(textS, sourceID: sourceS, now: Self.tBetween)
            let lateQueued = try await waitForMore(c.device, table: "chunks", before: 0)
            #expect(lateQueued, "C queued the late chunk")

            try await a.device.corpus.expunge(sourceID: sourceS, now: tExpungeLater)
            let erasedE2 = try await waitForMore(a.device, table: CorpusErasureStore.tableName, before: 0)
            #expect(erasedE2, "A queued E2")
            try await sync(a, b)
            try await sync(c, b)

            let lateRows = try await chunkRows(b.device, source: sourceS).filter { rowID($0) == Self.lateChunkID }
            #expect(lateRows.count == 1, "B holds \(lateRows.count) rows under the late chunk's frontier id, expected 1")
            #expect(lateRows.allSatisfy { text(of: $0).isEmpty }, "B kept text of the late chunk covered by E2")
            let keywords = try await keywordSources(b.device, "glaciers")
            #expect(!keywords.contains(sourceS), "the covered late chunk ranks in keyword recall")
            let recalled = try await recallSources(b.device, "glaciers")
            #expect(!recalled.contains(sourceS), "the covered late chunk ranks in recall")

            let chunksBefore = try await queued(a.device, table: "chunks")
            try await a.device.corpus.ingest(textS, sourceID: sourceS, now: tReingestLater)
            let readded = try await waitForMore(a.device, table: "chunks", before: chunksBefore)
            #expect(readded, "A queued the later re-add")
            try await sync(a, b)

            let live = try await liveRows(b.device, source: sourceS)
            #expect(live.count == 1, "B holds \(live.count) live chunks of S, expected the later re-add only")
            let liveT = try await liveRows(b.device, source: sourceT)
            #expect(liveT.count == 1 && text(of: liveT[0]) == textT, "the unaffected T is not live on B")
            try await retire(a, b, c)
        }
    }

    /// S-250 and S-249 over the real engine, with a third device that joins late. A
    /// runs two erase and re-add cycles on S and syncs with B; B exchanges back to A. C
    /// pulls only after all of that. C must hold both erasure facts, fold the later one,
    /// keep only the live re-add of S, and keep T live. Everything C holds comes from its
    /// own inbox, not from a forward by B.
    @Test func transportThirdDeviceConvergesOnAllImmutableFacts() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let relay = FederationRelay()
            let a = try await peer("third-a", on: relay)
            let b = try await peer("third-b", on: relay)
            let c = try await peer("third-c", on: relay)
            try await pair(a, b)
            try await pair(a, c)
            try await pair(c, b)

            try await a.device.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            try await a.device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            let ingested = try await waitForMore(a.device, table: "chunks", before: 0)
            #expect(ingested, "A queued the first chunks")
            try await sync(a, b)

            try await a.device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            let erasedE1 = try await waitForMore(a.device, table: CorpusErasureStore.tableName, before: 0)
            #expect(erasedE1, "A queued E1")
            try await sync(a, b)

            let chunksBeforeFirstReAdd = try await queued(a.device, table: "chunks")
            // E2 is asserted at tExpungeLater. Its held re-add must precede that
            // instant: the chunk clock cannot mint E2 before a later held chunk.
            try await a.device.corpus.ingest(textS, sourceID: sourceS, now: Self.tBetween)
            let firstReAdd = try await waitForMore(a.device, table: "chunks", before: chunksBeforeFirstReAdd)
            #expect(firstReAdd, "A queued the first re-add")
            try await sync(a, b)

            try await a.device.corpus.expunge(sourceID: sourceS, now: tExpungeLater)
            let erasedE2 = try await waitForMore(a.device, table: CorpusErasureStore.tableName, before: 0)
            #expect(erasedE2, "A queued E2")
            try await sync(a, b)

            let chunksBeforeSecondReAdd = try await queued(a.device, table: "chunks")
            try await a.device.corpus.ingest(textS, sourceID: sourceS, now: tReingestLater)
            let secondReAdd = try await waitForMore(a.device, table: "chunks", before: chunksBeforeSecondReAdd)
            #expect(secondReAdd, "A queued the second re-add")
            try await sync(a, b)
            try await sync(b, a)

            _ = try await CorpusKitSync.pull(engine: c.engine, corpus: c.device.corpus)

            let cRows = try await erasureRows(c.device, source: sourceS)
            #expect(cRows.count == 2, "C holds \(cRows.count) erasure rows for S, expected E1 and E2")
            let cFold = try await frontier(c.device, source: sourceS)
            #expect(cFold?.physicalTime == 1_800_000_200_000, "C did not fold to E2")
            let liveS = try await liveRows(c.device, source: sourceS)
            #expect(liveS.count == 1, "C holds \(liveS.count) live chunks of S, expected the later re-add only")
            let carriesText = liveS.allSatisfy { text(of: $0) == textS }
            #expect(carriesText, "C does not hold the later re-add's text")
            let liveT = try await liveRows(c.device, source: sourceT)
            #expect(liveT.count == 1 && text(of: liveT[0]) == textT, "the unaffected T is not live on C")
            try await retire(a, b, c)
        }
    }
}
