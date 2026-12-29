// CorpusErasureSyncTests.swift
//
// Gates for the replicated erasure fact (S-211, S-217, S-218): the
// `corpus_erasures` table, `Corpus.expunge(sourceID:now:)`, and the inbound
// sync seam `CorpusInboundSyncStorage` (CORPUSKIT_SPEC § 13).
// Gates cover write-once delivery, immutable fact folding, clock floors,
// stamp-bounded scrubbing, canonical UUID keys, operational read failures,
// transaction rollback, caller-independent conflict targets, ASCII-case table
// names and exact-key outbox retirement. The manifest gate is in
// SyncManifestTests; the unseeded clock-floor gate is in EstateHLCClockTests.
//
// Test composer. Devices A, B and C are each a standalone `Corpus` on its own
// on-disk SQLite estate (the backend production uses; a reopen needs a file);
// the M2 gate also opens one on InMemory, the backend whose upsert matches
// rows by the named conflict columns alone.
// Delivery to a device is what a sync engine does today: it hands the
// device's storage to `CorpusKitSync.inboundStorage(wrapping:)` and calls
// `rowStore.upsertSync(table:values:conflictColumns: ["id"])` (or
// `insertSync`) with the row the sending engine ships:
//   - a chunk: the sender's chunk row read BEFORE the sender's expunge (full
//     values, text included);
//   - a local scrub: an `{id}`-only upsert per scrubbed chunk (the shape a
//     column update of the scrubbed row ships as);
//   - the erasure: the sender's `corpus_erasures` row read after its expunge.
// The composer never copies a sender's scrubbed chunk rows: a scrubbed row
// delivered whole would leave the receiver scrubbed for the wrong reason.
// C-origin chunks are built with explicit full-width stamp columns and a
// packed `hlc` made from the same stamp, placed below or above the erasure
// stamp read from the receiver.
//
// Ingest and recall emit corpuskit.* metrics, so every test that ingests
// holds GlobalTestLock.shared (the CorpusTests rule).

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

// MARK: - Suite

@Suite("CorpusErasureSync", .serialized, .scratchDirectory)
struct CorpusErasureSyncTests {

    // MARK: Vectors

    /// The shared e1 literal pins the immutable source/stamp fact key.
    @Test func v1ErasureKeyIsNamespacedDigestPrefix() throws {
        let expected = try #require(UUID(uuidString: Self.v1ErasureKey))
        let stamp = HLC(physicalTime: 100, logicalCount: 0, nodeID: 1)
        #expect(CorpusErasureStore.erasureUUID(for: sourceS, stamp: stamp) == expected)
        #expect(CorpusErasureStore.erasureUUID(for: sourceS, stamp: stamp) != BundleStore.corpusUUID(for: sourceS))
        #expect(CorpusErasureStore.erasureUUID(for: sourceT, stamp: stamp) != expected)
        #expect(CorpusErasureStore.erasureUUID(for: sourceS,
            stamp: HLC(physicalTime: 100, logicalCount: 1, nodeID: 1)) != expected)
    }

    /// V2: a chunk is covered iff its stamp <= the erasure stamp, compared on
    /// (physical_time, logical_count, node_id); equal is covered. Erasure
    /// (100,0,1): (99,9,9) and (100,0,1) arrive scrubbed; (100,0,2),
    /// (100,1,0) and (101,0,0) arrive with their text.
    @Test(arguments: CorpusErasureDelivery.allCases)
    func v2CoverageIsLexicographicAndInclusive(delivery: CorpusErasureDelivery) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            try await deliver(
                "corpus_erasures",
                Self.erasureRow(source: sourceS, stamp: HLC(physicalTime: 100, logicalCount: 0, nodeID: 1)),
                to: b.storage)

            let cases: [(HLC, Bool)] = [
                (HLC(physicalTime: 99, logicalCount: 9, nodeID: 9), true),
                (HLC(physicalTime: 100, logicalCount: 0, nodeID: 1), true),
                (HLC(physicalTime: 100, logicalCount: 0, nodeID: 2), false),
                (HLC(physicalTime: 100, logicalCount: 1, nodeID: 0), false),
                (HLC(physicalTime: 101, logicalCount: 0, nodeID: 0), false)
            ]
            for (index, (chunkStamp, covered)) in cases.enumerated() {
                let id = foreignID(index + 1)
                try await deliver(
                    "chunks",
                    foreignChunk(id: id, source: sourceS, text: "vector two chunk \(index)", stamp: chunkStamp),
                    to: b.storage, via: delivery)
                let row = try #require(try await chunkRow(b.storage, id: id))
                if covered {
                    #expect(isScrubbed(row), "chunk \(chunkStamp) is covered by (100,0,1) and must arrive scrubbed")
                } else {
                    #expect(row["text"] == .text("vector two chunk \(index)"),
                            "chunk \(chunkStamp) is after (100,0,1) and must keep its text")
                    #expect(row["content_hash"] == .blob(Self.foreignHash))
                }
            }
        }
    }

    /// V3 (held wins): held (100,0,1), incoming (90,5,2) -> stored (100,0,1).
    /// No Rust twin by name: covered by `v3_erasure_merge_keeps_the_maximum_stamp`.
    @Test func v3LowerIncomingStampKeepsHeld() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            let held = HLC(physicalTime: 100, logicalCount: 0, nodeID: 1)
            try await deliver("corpus_erasures", Self.erasureRow(source: sourceS, stamp: held), to: b.storage)
            try await deliver(
                "corpus_erasures",
                Self.erasureRow(source: sourceS, stamp: HLC(physicalTime: 90, logicalCount: 5, nodeID: 2)),
                to: b.storage)

            let rows = try await erasureRows(b.storage)
            #expect(rows.count == 2)
            #expect(Set(rows.compactMap(stamp(of:))) == [held, HLC(physicalTime: 90, logicalCount: 5, nodeID: 2)])
            #expect(try await heldErasureStamp(b.storage, source: sourceS) == held)
        }
    }

    /// V3 (incoming wins): held (100,0,1), incoming (100,1,1) -> stored
    /// (100,1,1), and the raised stamp scrubs a chunk it newly covers. A
    /// repeat of the same row changes nothing (idempotent).
    /// No Rust twin by name: covered by `v3_erasure_merge_keeps_the_maximum_stamp`.
    @Test func v3HigherIncomingStampRaisesAndScrubsNewlyCovered() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeDevice("B", prefix: "corpus-erasure-")
            try await deliver(
                "corpus_erasures",
                Self.erasureRow(source: sourceS, stamp: HLC(physicalTime: 100, logicalCount: 0, nodeID: 1)),
                to: b.storage)
            let between = foreignID(1)
            try await deliver(
                "chunks",
                foreignChunk(id: between, source: sourceS, text: "between the stamps",
                             stamp: HLC(physicalTime: 100, logicalCount: 0, nodeID: 5)),
                to: b.storage)
            let before = try #require(try await chunkRow(b.storage, id: between))
            #expect(before["text"] == .text("between the stamps"),
                    "(100,0,5) is after (100,0,1): stored with its text")

            let raised = HLC(physicalTime: 100, logicalCount: 1, nodeID: 1)
            try await deliver("corpus_erasures", Self.erasureRow(source: sourceS, stamp: raised), to: b.storage)
            try await deliver("corpus_erasures", Self.erasureRow(source: sourceS, stamp: raised), to: b.storage)

            let rows = try await erasureRows(b.storage)
            #expect(rows.count == 2)
            #expect(Set(rows.compactMap(stamp(of:))) == [HLC(physicalTime: 100, logicalCount: 0, nodeID: 1), raised])
            #expect(try await heldErasureStamp(b.storage, source: sourceS) == raised)
            let after = try #require(try await chunkRow(b.storage, id: between))
            #expect(isScrubbed(after), "(100,0,5) <= (100,1,1): the raised stamp scrubs it")
        }
    }

    /// A lower immutable fact leaves the folded frontier unchanged; a duplicate
    /// writes nothing. Both still run the bounded scrub with the folded
    /// frontier. The chunk here is written locally, past the seam, and
    /// stamped between the incoming and the held stamps, so only the stored
    /// stamp covers it. A device that received only an erasure holds a
    /// `corpus_metadata` row with a NULL root.
    @Test func c3LowerInboundErasureScrubsWithTheStoredStamp() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let b = try await makeDevice("c3-lower", prefix: "corpus-erasure-")
            let held = HLC(physicalTime: Self.millis(tReingest), logicalCount: 0, nodeID: 2)
            try await deliver("corpus_erasures", Self.erasureRow(source: sourceS, stamp: held), to: b.storage)
            #expect(try await merkleRootColumn(b.storage, source: sourceS) == .null,
                    "an erasure-only device holds a NULL root row")

            let between = HLC(physicalTime: Self.millis(tExpunge), logicalCount: 0, nodeID: 2)
            let id = foreignID(1)
            _ = try await b.storage.rowStore.insert(
                table: "chunks",
                values: foreignChunk(id: id, source: sourceS, text: "written past the seam", stamp: between))
            let lower = HLC(physicalTime: Self.millis(tIngest), logicalCount: 0, nodeID: 2)
            for (name, incoming) in [("lower", lower), ("equal", held)] {
                try await deliver("corpus_erasures", Self.erasureRow(source: sourceS, stamp: incoming), to: b.storage)
                #expect(try await heldErasureStamp(b.storage, source: sourceS) == held,
                        "\(name): the held stamp stays")
            }
            let stored = try #require(try await chunkRow(b.storage, id: id), "chunk held")
            #expect(stored["text"] == .text(""), "the scrub ran with the stored stamp")
            #expect(isNull(stored["content_hash"]))
            #expect(try await merkleRootColumn(b.storage, source: sourceS) == .null)
        }
    }
}
