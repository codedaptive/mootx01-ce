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
    // MARK: G1

    /// G1: A ingests S; B receives S's chunks; A expunges S; the `{id}` scrub
    /// updates then the erasure row reach B. Every S chunk on B is scrubbed and
    /// S's root on B is NULL.
    @Test func g1TwoDeviceExpungeScrubsReceiver() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("A", prefix: "corpus-erasure-")
            var b = try await makeDevice("B", prefix: "corpus-erasure-")
            let shipped = try await ingestS(on: a)
            try await deliverChunks(shipped, to: b.storage)

            // Reopen B so its open-time recompute gives S a root: the NULL
            // asserted below is then a change, not a row that never existed.
            b = try await reopen(b)
            let receivedRows = try await chunkRows(b.storage, source: sourceS)
            #expect(receivedRows.count == shipped.count)
            #expect(receivedRows.allSatisfy { $0["text"] != .text("") })
            let rootBeforeErasure = try await rootIsNull(b.storage, source: sourceS)
            #expect(!rootBeforeErasure, "precondition: B holds a root for S before the erasure")

            let erasure = try await expungeS(on: a, now: tExpunge)
            try await deliverScrubs(of: shipped, to: b.storage)
            try await deliver("corpus_erasures", erasure.values, to: b.storage)

            let rows = try await chunkRows(b.storage, source: sourceS)
            #expect(rows.count == shipped.count)
            for row in rows {
                #expect(row["text"] == .text(""), "S chunk on B must have empty text")
                #expect(isNull(row["content_hash"]), "S chunk on B must have a NULL content_hash")
            }
            #expect(try await rootIsNull(b.storage, source: sourceS),
                    "a fully erased source's merkle_root must be NULL on B")
        }
    }

    // MARK: G2

    /// G2: B holds the erasure (stamp E); a C-origin full chunk for S stamped
    /// below E arrives and is stored scrubbed, other columns as received.
    /// Rust twins: `g2_late_pre_erasure_chunk_arrives_scrubbed_on_upsert` and `g2_late_pre_erasure_chunk_arrives_scrubbed_on_insert`.
    @Test(arguments: CorpusErasureDelivery.allCases)
    func g2LatePreErasureChunkArrivesScrubbed(delivery: CorpusErasureDelivery) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let (b, e) = try await receiverHoldingErasure()
            let below = HLC(physicalTime: e.physicalTime - 1, logicalCount: 0, nodeID: Self.deviceCNode)
            let id = foreignID(1)
            try await deliver(
                "chunks",
                foreignChunk(id: id, source: sourceS, text: "late copy from C", stamp: below),
                to: b.storage, via: delivery)

            let row = try #require(try await chunkRow(b.storage, id: id))
            #expect(row["text"] == .text(""))
            #expect(isNull(row["content_hash"]))
            #expect(row["source_id"] == .text(sourceS))
            #expect(stamp(of: row) == below, "stamp columns are stored as received")
            #expect(try await rootIsNull(b.storage, source: sourceS))
        }
    }

    /// G2b: B already holds a chunk id scrubbed; a full row with text for that
    /// id arrives (again as shipped, and with a stamp after E, which coverage
    /// alone would let through) and the held row does not change (write-once).
    @Test(arguments: CorpusErasureDelivery.allCases)
    func g2bHeldScrubbedChunkIsWriteOnce(delivery: CorpusErasureDelivery) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let a = try await makeDevice("A", prefix: "corpus-erasure-")
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            let shipped = try await ingestS(on: a)
            try await deliverChunks(shipped, to: b.storage, via: delivery)
            let erasure = try await expungeS(on: a, now: tExpunge)
            try await deliverScrubs(of: shipped, to: b.storage)
            try await deliver("corpus_erasures", erasure.values, to: b.storage)
            let e = try #require(try await heldErasureStamp(b.storage, source: sourceS))

            // The same full row redelivered (an engine retry): still scrubbed.
            let first = shipped[0]
            let firstID = try #require(rowUUID(first["id"]))
            try await redeliver("chunks", first.values, to: b.storage, via: delivery)
            let afterRetry = try #require(try await chunkRow(b.storage, id: firstID))
            #expect(isScrubbed(afterRetry), "a redelivered full row must not restore text")

            // A full row for the held id carrying a stamp after E: coverage
            // would admit it, write-once must not.
            var forged = first.values
            let above = HLC(physicalTime: e.physicalTime + 1, logicalCount: 0, nodeID: Self.deviceCNode)
            forged["hlc"] = .hlc(above)
            forged["physical_time"] = .int(above.physicalTime)
            forged["logical_count"] = .int(Int64(above.logicalCount))
            forged["node_id"] = .int(Int64(above.nodeID))
            forged["content_hash"] = .blob(Self.foreignHash)
            try await redeliver("chunks", forged, to: b.storage, via: delivery)
            let afterForged = try #require(try await chunkRow(b.storage, id: firstID))
            #expect(isScrubbed(afterForged), "a held chunk id is write-once: no column changes")
            #expect(stamp(of: afterForged) == stamp(of: first), "the held stamp is unchanged")
        }
    }

    // MARK: G3

    /// G3: a chunk for S stamped after E arrives at B with its text and
    /// content_hash.
    @Test func g3PostErasureChunkKeepsContent() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let (b, e) = try await receiverHoldingErasure()
            let above = HLC(physicalTime: e.physicalTime + 1, logicalCount: 0, nodeID: Self.deviceCNode)
            let id = foreignID(2)
            try await deliver(
                "chunks",
                foreignChunk(id: id, source: sourceS, text: "written after the erasure", stamp: above),
                to: b.storage)

            let row = try #require(try await chunkRow(b.storage, id: id))
            #expect(row["text"] == .text("written after the erasure"))
            #expect(row["content_hash"] == .blob(Self.foreignHash))
            #expect(stamp(of: row) == above)
        }
    }
}
