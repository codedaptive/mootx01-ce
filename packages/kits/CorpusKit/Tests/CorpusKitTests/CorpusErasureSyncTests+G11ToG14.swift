// Past 150 lines: erasure-sync guarantees G11 to G14 (the chunk clock floor, refused inbound erasure rows, the dominating expunge stamp), four tests, two of them argument tables; the suite's files follow the spec's numbering.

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
    // MARK: G11, G12 (the chunk clock floor)

    /// G11: the open seed covers erasure stamps. A expunges S (stamp E),
    /// reopens, and ingests S with new text at a `now` earlier than E's
    /// physical time: every new chunk is stamped after E, so a peer holding E
    /// stores them with their text.
    @Test func g11ReopenSeedsChunkClockAboveErasure() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            var a = try await makeDevice("A", prefix: "corpus-erasure-")
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            let original = try await ingestS(on: a)
            let erasure = try await expungeS(on: a, now: tExpunge)
            let e = try #require(stamp(of: erasure))
            try await deliver("corpus_erasures", erasure.values, to: b.storage)

            a = try await reopen(a)
            try #require(Self.millis(Self.tForeign) < e.physicalTime, "precondition: the re-ingest instant is before E")
            try await a.corpus.ingest(textSReingested, sourceID: sourceS, now: Self.tForeign)
            let originalIDs = Set(original.compactMap { rowUUID($0["id"]) })
            let fresh = try await chunkRows(a.storage, source: sourceS)
                .filter { !originalIDs.contains(rowUUID($0["id"]) ?? UUID()) }
            try #require(!fresh.isEmpty, "re-ingest with different text must write new chunk ids")
            for row in fresh {
                let chunkStamp = try #require(stamp(of: row))
                #expect(chunkStamp > e, "a chunk stamped after a reopen is after the held erasure \(e)")
            }

            try await deliverChunks(fresh, to: b.storage)
            for row in fresh {
                let id = try #require(rowUUID(row["id"]))
                let received = try #require(try await chunkRow(b.storage, id: id))
                #expect(received["text"] == row["text"], "B, holding E, stores the new chunk with its text")
                #expect(received["content_hash"] == row["content_hash"])
            }
        }
    }

    /// G12: receipt raises the clock. B receives E, whose physical time is
    /// ahead of B's clock, then ingests S with new text at an earlier `now`:
    /// every new chunk is stamped after E. Both clock states a live corpus
    /// can be in when E arrives.
    @Test(arguments: ReceiverClock.allCases)
    func g12ReceivedErasureRaisesChunkClock(clock: ReceiverClock) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("A", prefix: "corpus-erasure-")
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            if clock == .stamping {
                try await b.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            }
            _ = try await ingestS(on: a)
            let erasure = try await expungeS(on: a, now: tExpunge)
            let e = try #require(stamp(of: erasure))
            try await deliver("corpus_erasures", erasure.values, to: b.storage)

            try #require(Self.millis(Self.tForeign) < e.physicalTime, "precondition: B's ingest instant is before E")
            try await b.corpus.ingest(textSReingested, sourceID: sourceS, now: Self.tForeign)
            let rows = try await chunkRows(b.storage, source: sourceS)
            try #require(!rows.isEmpty, "B's ingest of S wrote no chunk rows")
            for row in rows {
                let chunkStamp = try #require(stamp(of: row))
                #expect(chunkStamp > e, "B stamps after the received erasure \(e)")
                #expect(row["text"] != .text(""), "B's own new S chunk keeps its text")
            }
        }
    }

    // MARK: G13 (refused inbound erasure rows)

    /// An inbound erasure row whose `id` is not `erasureUUID(source_id, own stamp)`,
    /// or whose `source_id` or stamp columns cannot be read, is refused with
    /// `StorageError.constraintViolation` and writes nothing: no erasure row,
    /// and B's chunks of the named source keep their text.
    @Test(arguments: CorpusErasureDelivery.allCases)
    func g13MalformedOrMiskeyedErasureIsRefused(delivery: CorpusErasureDelivery) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("A", prefix: "corpus-erasure-")
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            let shipped = try await ingestS(on: a)
            try await deliverChunks(shipped, to: b.storage)
            let valid = Self.erasureRow(source: sourceS, stamp: HLC(physicalTime: Self.millis(tExpunge),
                                                               logicalCount: 0, nodeID: 1))

            var refused: [(String, [String: TypedValue])] = []
            var otherKey = valid
            otherKey["id"] = .uuid(CorpusErasureStore.erasureUUID(for: sourceT,
                stamp: HLC(physicalTime: Self.millis(tExpunge), logicalCount: 0, nodeID: 1)))
            refused.append(("the id of another source", otherKey))
            var randomKey = valid
            randomKey["id"] = .uuid(foreignID(99))
            refused.append(("an unrelated id", randomKey))
            var textKey = valid
            textKey["id"] = .text(foreignID(99).uuidString.lowercased())
            refused.append(("an unrelated id as text", textKey))
            var noKey = valid
            noKey["id"] = nil
            refused.append(("no id", noKey))
            var noSource = valid
            noSource["source_id"] = nil
            refused.append(("no source_id", noSource))
            var intSource = valid
            intSource["source_id"] = .int(7)
            refused.append(("a non-text source_id", intSource))
            var noPhysical = valid
            noPhysical["physical_time"] = nil
            refused.append(("no physical_time", noPhysical))
            var textLogical = valid
            textLogical["logical_count"] = .text("0")
            refused.append(("a non-integer logical_count", textLogical))
            var wideNode = valid
            wideNode["node_id"] = .int(Int64(Int32.max) + 1)
            refused.append(("a node_id outside Int32", wideNode))
            var wideLogical = valid
            wideLogical["logical_count"] = .int(Int64(Int32.min) - 1)
            refused.append(("a logical_count outside Int32", wideLogical))

            for (name, values) in refused {
                let error = await thrownError {
                    try await deliver("corpus_erasures", values, to: b.storage, via: delivery)
                }
                #expect(isConstraintViolation(error),
                        "an erasure row with \(name) is refused as a constraint violation, got \(String(describing: error))")
            }
            #expect(try await erasureRows(b.storage).isEmpty, "a refused erasure row writes nothing")
            for row in try await chunkRows(b.storage, source: sourceS) {
                #expect(row["text"] != .text(""), "a refused erasure row scrubs nothing")
            }

            // The fact's text form in either case is the same stored typed key.
            let validKey = try #require(rowUUID(valid["id"]))
            var lowerKey = valid
            lowerKey["id"] = .text(validKey.uuidString.lowercased())
            try await deliver("corpus_erasures", lowerKey, to: b.storage, via: delivery)
            var upperKey = valid
            upperKey["id"] = .text(validKey.uuidString)
            try await deliver("corpus_erasures", upperKey, to: b.storage, via: delivery)
            let stored = try await erasureRows(b.storage)
            #expect(stored.count == 1)
            #expect(rowUUID(stored.first?["id"]) == validKey)
        }
    }

    // MARK: G14 (round 3, R1: the expunge stamp dominates every held chunk)

    /// G14: B holds S's chunks stamped ahead of B's own clock (A's chunks and
    /// a C-origin chunk with a higher logical count and node, all received
    /// through B's seam), then expunges S at an earlier `now`. Every S chunk
    /// on B is scrubbed (text, content_hash, root), B's erasure stamp is after
    /// every one of them, and B's erasure delivered to A scrubs A's copies.
    @Test func g14ExpungeDominatesHeldPeerChunks() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("A", prefix: "corpus-erasure-")
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            let shipped = try await ingestS(on: a, now: Self.tAhead)
            try await deliverChunks(shipped, to: b.storage)
            let peerStamp = HLC(physicalTime: Self.millis(Self.tAhead) + 10, logicalCount: 5, nodeID: Self.deviceCNode)
            let peerChunk = foreignChunk(id: foreignID(1), source: sourceS,
                                         text: "C's copy, stamped ahead", stamp: peerStamp)
            try await deliver("chunks", peerChunk, to: b.storage)
            try await deliver("chunks", peerChunk, to: a.storage)

            let held = try await chunkRows(b.storage, source: sourceS)
            try #require(held.count == shipped.count + 1)
            for row in held {
                let chunkStamp = try #require(stamp(of: row))
                try #require(Self.millis(tExpunge) < chunkStamp.physicalTime,
                             "precondition: B's expunge instant is before every held S chunk")
            }

            let erasure = try await expungeS(on: b, now: tExpunge)
            let e = try #require(stamp(of: erasure))
            for row in try await chunkRows(b.storage, source: sourceS) {
                let chunkStamp = try #require(stamp(of: row))
                #expect(chunkStamp < e, "B's erasure stamp \(e) is after the held chunk \(chunkStamp)")
                #expect(isScrubbed(row), "every S chunk B holds is scrubbed by B's own expunge")
            }
            #expect(try await rootIsNull(b.storage, source: sourceS))

            try await deliver("corpus_erasures", erasure.values, to: a.storage)
            let onA = try await chunkRows(a.storage, source: sourceS)
            #expect(onA.count == shipped.count + 1)
            for row in onA {
                #expect(isScrubbed(row), "B's erasure scrubs every copy A holds")
            }
            #expect(try await rootIsNull(a.storage, source: sourceS))
        }
    }
}
