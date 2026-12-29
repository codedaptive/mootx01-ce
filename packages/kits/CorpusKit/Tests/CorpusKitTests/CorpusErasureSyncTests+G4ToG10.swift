// Past 150 lines: erasure-sync guarantees G4 to G10, seven tests over G4 to G8 and G10, one of them G7's held-chunk table; the suite's files follow the spec's numbering.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasureSyncTests {
    // MARK: G4

    /// A and B expunge S at different instants and exchange immutable facts.
    /// Each keeps both original rows and folds the maximum stamp. A third
    /// device receiving them in either order converges on the same two facts.
    @Test func g4ConcurrentExpungesConvergeOnMaxStamp() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("A", prefix: "corpus-erasure-")
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            _ = try await ingestS(on: a)
            _ = try await ingestS(on: b)
            let rowA = try await expungeS(on: a, now: tExpunge)
            let rowB = try await expungeS(on: b, now: tExpungeLater)
            let stampA = try #require(stamp(of: rowA))
            let stampB = try #require(stamp(of: rowB))
            try #require(stampA < stampB, "precondition: the later expunge mints the larger stamp")

            try await deliver("corpus_erasures", rowB.values, to: a.storage)
            try await deliver("corpus_erasures", rowA.values, to: b.storage)

            let cAB = try await makeDevice("C-ab", prefix: "corpus-erasure-")
            try await deliver("corpus_erasures", rowA.values, to: cAB.storage)
            try await deliver("corpus_erasures", rowB.values, to: cAB.storage)
            let cBA = try await makeDevice("C-ba", prefix: "corpus-erasure-")
            try await deliver("corpus_erasures", rowB.values, to: cBA.storage)
            try await deliver("corpus_erasures", rowA.values, to: cBA.storage)

            let expectedKeys = Set([rowA, rowB].compactMap { rowUUID($0["id"]) })
            for (name, device) in [("A", a), ("B", b), ("C-ab", cAB), ("C-ba", cBA)] {
                let rows = try await erasureRows(device.storage)
                #expect(rows.count == 2, "\(name) holds both immutable erasure facts")
                #expect(Set(rows.compactMap { rowUUID($0["id"]) }) == expectedKeys)
                #expect(rows.allSatisfy { $0["source_id"] == .text(sourceS) })
                #expect(Set(rows.compactMap(stamp(of:))) == [stampA, stampB], "\(name): neither fact was overwritten")
                #expect(try await heldErasureStamp(device.storage, source: sourceS) == stampB)
            }
        }
    }

    // MARK: G5

    /// G5: A expunges S and later re-ingests S with different text. The new
    /// chunks hold text and are recalled, the erasure row stays, and the new
    /// chunks delivered to B (which holds the erasure) keep their text.
    @Test func g5ReingestAfterErasureCarriesNewContent() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("A", prefix: "corpus-erasure-")
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            let original = try await ingestS(on: a)
            let erasure = try await expungeS(on: a, now: tExpunge)
            let e = try #require(stamp(of: erasure))
            try await deliver("corpus_erasures", erasure.values, to: b.storage)

            try await a.corpus.ingest(textSReingested, sourceID: sourceS, now: tReingest)
            let originalIDs = Set(original.compactMap { rowUUID($0["id"]) })
            let fresh = try await chunkRows(a.storage, source: sourceS)
                .filter { !originalIDs.contains(rowUUID($0["id"]) ?? UUID()) }
            try #require(!fresh.isEmpty, "re-ingest with different text must write new chunk ids")
            for row in fresh {
                #expect(row["text"] != .text(""))
                #expect(!isNull(row["content_hash"]))
                let chunkStamp = try #require(stamp(of: row))
                #expect(chunkStamp > e, "a re-ingested chunk is stamped after the erasure")
            }

            let hits = try await a.corpus.recall("lighthouse schooner foghorns", limit: 10, now: tReingest)
            #expect(hits.contains { $0.chunk.sourceID == sourceS && !$0.chunk.text.isEmpty },
                    "the re-ingested S content must be recalled")

            let held = try await erasureRows(a.storage)
            #expect(held.count == 1, "re-ingest must not delete the erasure row")
            #expect(held.first.flatMap(stamp(of:)) == e)

            try await deliverChunks(fresh, to: b.storage)
            for row in fresh {
                let id = try #require(rowUUID(row["id"]))
                let received = try #require(try await chunkRow(b.storage, id: id))
                #expect(received["text"] == row["text"], "a chunk after E arrives with its text")
                #expect(received["content_hash"] == row["content_hash"])
            }
        }
    }

    // MARK: G6

    /// G6: the erasure record is never retracted: it survives re-ingest,
    /// `destroyRecallIndex()`, and a seam `deleteSync` on `corpus_erasures`
    /// (which reports 0 rows).
    @Test func g6ErasureRowIsNeverRetracted() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("A", prefix: "corpus-erasure-")
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            _ = try await ingestS(on: a)
            let erasure = try await expungeS(on: a, now: tExpunge)
            let e = try #require(stamp(of: erasure))

            try await a.corpus.ingest(textSReingested, sourceID: sourceS, now: tReingest)
            #expect(try await erasureRows(a.storage).count == 1, "survives re-ingest")

            try await a.corpus.destroyRecallIndex()
            let afterDestroy = try await erasureRows(a.storage)
            #expect(afterDestroy.count == 1, "survives destroyRecallIndex")
            #expect(afterDestroy.first.flatMap(stamp(of:)) == e)

            try await deliver("corpus_erasures", erasure.values, to: b.storage)
            let seam = CorpusKitSync.inboundStorage(wrapping: b.storage)
            let bySource = try await seam.rowStore.deleteSync(
                table: "corpus_erasures",
                where: .eq(Column(table: "corpus_erasures", name: "source_id"), .text(sourceS)))
            let byKey = try await seam.rowStore.deleteSync(
                table: "corpus_erasures",
                where: .eq(Column(table: "corpus_erasures", name: "id"),
                           .uuid(CorpusErasureStore.erasureUUID(for: sourceS, stamp: e))))
            #expect(bySource == 0)
            #expect(byKey == 0)
            let afterDelete = try await erasureRows(b.storage)
            #expect(afterDelete.count == 1, "an inbound delete never retracts the erasure")
            #expect(afterDelete.first.flatMap(stamp(of:)) == e)
        }
    }

    // MARK: G7

    /// G7: a source with no erasure is untouched by the seam. B holds S's
    /// erasure; T's rows (A's own, and C-origin rows stamped below and above
    /// S's E) keep text and content_hash.
    @Test func g7NonErasedSourcePassesThroughUnchanged() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("A", prefix: "corpus-erasure-")
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            try await a.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            let shippedT = try await chunkRows(a.storage, source: sourceT)
            try #require(!shippedT.isEmpty)
            _ = try await ingestS(on: a)
            let erasure = try await expungeS(on: a, now: tExpunge)
            try await deliver("corpus_erasures", erasure.values, to: b.storage)
            let e = try #require(try await heldErasureStamp(b.storage, source: sourceS))

            try await deliverChunks(shippedT, to: b.storage)
            for row in shippedT {
                let id = try #require(rowUUID(row["id"]))
                let received = try #require(try await chunkRow(b.storage, id: id))
                #expect(received["text"] == row["text"])
                #expect(received["content_hash"] == row["content_hash"])
                #expect(!isNull(received["content_hash"]))
            }

            let stamps = [
                HLC(physicalTime: e.physicalTime - 1, logicalCount: 0, nodeID: Self.deviceCNode),
                HLC(physicalTime: e.physicalTime + 1, logicalCount: 0, nodeID: Self.deviceCNode)
            ]
            for (index, chunkStamp) in stamps.enumerated() {
                let id = foreignID(10 + index)
                try await deliver(
                    "chunks",
                    foreignChunk(id: id, source: sourceT, text: "T from C \(index)", stamp: chunkStamp),
                    to: b.storage)
                let row = try #require(try await chunkRow(b.storage, id: id))
                #expect(row["text"] == .text("T from C \(index)"))
                #expect(row["content_hash"] == .blob(Self.foreignHash))
            }
        }
    }

    /// G7b: write-once isolated from erasure. B holds T's chunks (T is never
    /// erased, so no erasure rule applies to them); each is redelivered with
    /// different text and a different content_hash, and the stored text and
    /// content_hash do not change. The redelivery must also return normally
    /// on both writes (the seam's documented no-op), so the backend's own
    /// primary-key refusal of a duplicate `insertSync` cannot stand in for
    /// write-once.
    @Test(arguments: CorpusErasureDelivery.allCases)
    func g7bHeldUncoveredChunkIsWriteOnce(delivery: CorpusErasureDelivery) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("A", prefix: "corpus-erasure-")
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            try await a.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            let shippedT = try await chunkRows(a.storage, source: sourceT)
            try #require(!shippedT.isEmpty)
            try await deliverChunks(shippedT, to: b.storage)
            #expect(try await erasureRows(b.storage).isEmpty, "precondition: B holds no erasure")

            for row in shippedT {
                var altered = row.values
                altered["text"] = .text("a different text for a held id")
                altered["content_hash"] = .blob(Self.foreignHash)
                try await deliver("chunks", altered, to: b.storage, via: delivery)
                let id = try #require(rowUUID(row["id"]))
                let stored = try #require(try await chunkRow(b.storage, id: id))
                #expect(stored["text"] == row["text"], "a held chunk id keeps its text")
                #expect(stored["content_hash"] == row["content_hash"],
                        "a held chunk id keeps its content_hash")
            }
        }
    }

    // MARK: G8

    /// G8: the local expunge's fields on A: S chunks scrubbed, root NULL, one
    /// erasure row stamped from the chunk clock at `now` (after every S chunk),
    /// and `removed_sources.removed_at == now` (no wall-clock read). After a
    /// reopen the root is still NULL (open-time recompute skips scrubbed rows).
    @Test func g8LocalExpungeWritesFieldsAndErasureRow() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            var a = try await makeDevice("A", prefix: "corpus-erasure-")
            let shipped = try await ingestS(on: a)
            let rootBeforeExpunge = try await rootIsNull(a.storage, source: sourceS)
            try #require(!rootBeforeExpunge, "precondition: ingest gives S a root")

            let erasure = try await expungeS(on: a, now: tExpunge)

            let rows = try await chunkRows(a.storage, source: sourceS)
            #expect(rows.count == shipped.count, "expunge keeps the structural rows")
            for row in rows {
                #expect(row["text"] == .text(""))
                #expect(isNull(row["content_hash"]))
            }
            #expect(try await rootIsNull(a.storage, source: sourceS))

            let e = try #require(stamp(of: erasure))
            #expect(rowUUID(erasure["id"]) == CorpusErasureStore.erasureUUID(for: sourceS, stamp: e))
            #expect(erasure["source_id"] == .text(sourceS))
            #expect(e.physicalTime == Self.millis(tExpunge), "the stamp is minted at the caller's now")
            for row in shipped {
                let chunkStamp = try #require(stamp(of: row))
                #expect(chunkStamp <= e, "every S chunk is covered by the minted stamp")
            }
            #expect(try await heldErasureStamp(a.storage, source: sourceS) == e)
            #expect(try await removedAt(a.storage, source: sourceS) == tExpunge,
                    "removed_at takes the caller's now")

            a = try await reopen(a)
            #expect(try await rootIsNull(a.storage, source: sourceS),
                    "the open-time recompute must keep a fully erased source's root NULL")
            let reopenedRows = try await chunkRows(a.storage, source: sourceS)
            #expect(reopenedRows.allSatisfy(isScrubbed))
            #expect(try await erasureRows(a.storage).count == 1)
        }
    }

    // MARK: G10

    /// G10: `corpus_erasures` is standalone-only: the attached exclusion list
    /// names it and the attached profile declares no such table.
    @Test func g10AttachedProfileExcludesErasures() {
        #expect(CorpusSchemaProfile.attachedExcludedTables.contains("corpus_erasures"))
        let attached = Set(CorpusSchemaProfile.attachedComponentDeclarations.flatMap(\.tables).map(\.name))
        #expect(!attached.contains("corpus_erasures"))
        #expect(attached.isDisjoint(with: CorpusSchemaProfile.attachedExcludedTables))
    }
}
