// EstateHLCClockTests: seeding tests. The suite and its traits are declared in EstateHLCClockTests.swift.
// Past 150 lines: the clock seeding cases (seed, raise while unseeded, unseeded refusal, registry identity, the rows read on open), eight tests of one seed path.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import CorpusKit

extension EstateHLCClockTests {
    /// Seeding never fails. A stored seed is used as stored, however far it sits
    /// from the caller's instant.
    @Test func seedFarBehindTheCallerInstantIsUsedAsStored() throws {
        let clock = EstateHLCClock()
        clock.seed(HLC(physicalTime: 5, logicalCount: 0, nodeID: 1))
        #expect(try clock.chunkStamps(count: 1, now: Int64.max) == [HLC(physicalTime: Int64.max, logicalCount: 0, nodeID: 1)])
    }

    /// R7 (build contract corpus-erasure-fact-s211 § 10): a raise while the
    /// clock is unseeded is remembered, and the seed installs as the greater
    /// of the persisted seed and the remembered floor. The floor alone is not a
    /// seed, a lower raise never lowers it, and a persisted seed above it wins.
    /// Twin of Rust `raise_while_unseeded_is_applied_when_the_seed_installs`.
    @Test func raiseWhileUnseededIsAppliedWhenTheSeedInstalls() throws {
        let floor = HLC(physicalTime: 2_000, logicalCount: 4, nodeID: 7)

        let below = EstateHLCClock()
        below.raise(atLeast: floor)
        #expect(below.needsSeed, "a remembered floor is not a seed")
        below.seed(HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 1))
        let first = try below.chunkStamps(count: 1, now: 500)[0]
        #expect(first > floor, "the first stamp after a seed below the floor is after the floor, got \(first)")
        #expect(first == HLC(physicalTime: 2_000, logicalCount: 5, nodeID: 1))

        let empty = EstateHLCClock()
        empty.raise(atLeast: floor)
        empty.seed(nil)
        #expect(try empty.chunkStamps(count: 1, now: 500) == [HLC(physicalTime: 2_000, logicalCount: 5, nodeID: 1)])

        let lowered = EstateHLCClock()
        lowered.raise(atLeast: floor)
        lowered.raise(atLeast: HLC(physicalTime: 1_500, logicalCount: 9, nodeID: 1))
        lowered.seed(nil)
        #expect(try lowered.chunkStamps(count: 1, now: 500) == [HLC(physicalTime: 2_000, logicalCount: 5, nodeID: 1)],
                "a lower raise never lowers the remembered floor")

        let above = EstateHLCClock()
        above.raise(atLeast: floor)
        above.seed(HLC(physicalTime: 3_000, logicalCount: 2, nodeID: 1))
        #expect(try above.chunkStamps(count: 1, now: 500) == [HLC(physicalTime: 3_000, logicalCount: 3, nodeID: 1)],
                "a persisted seed above the floor is used as stored")
    }

    @Test func unseededChunkClockRefusesToStamp() throws {
        let clock = EstateHLCClock()
        for count in [0, 1] {
            #expect(throws: CorpusKitError.invalidConfiguration("Estate chunk clock must be seeded before stamping")) {
                try clock.chunkStamps(count: count, now: 1000)
            }
        }
    }

    @Test func registryUsesWeakInstanceIdentity() throws {
        let first = try makeScratchStorage()
        let same = try EstateHLCClock.shared(storage: first)
        #expect(same === (try EstateHLCClock.shared(storage: first)))
        let different = try makeScratchStorage()
        #expect(same !== (try EstateHLCClock.shared(storage: different)))
        weak var released: SQLiteStorage?
        let retired: EstateHLCClock
        do {
            let temporary = try makeScratchStorage()
            released = temporary
            retired = try EstateHLCClock.shared(storage: temporary)
        }
        #expect(released == nil)
        // Keep the retired clock alive while its weak key is swept. Regardless
        // of allocator address reuse a fresh storage must never alias it.
        let replacement = try makeScratchStorage()
        #expect(retired !== (try EstateHLCClock.shared(storage: replacement)))
    }

    @Test func decodedSeedOrderBeatsPackedOrder() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            try await storage.migrate(to: BundleStore.schemaDeclaration)
            let store = BundleStore(storage: storage)
            let early = HLC(physicalTime: 1000, logicalCount: 5, nodeID: 1)
            let late = HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1)
            // The packed form orders logical bits first, so the packed maximum is
            // the earlier row. The seed must follow the full-width order.
            #expect(early.packed > late.packed)
            try await store.insert([
                Chunk(sourceID: "seed-early", startOffset: 0, length: 5, text: "Early", hlc: early),
                Chunk(sourceID: "seed-late", startOffset: 0, length: 4, text: "Late", hlc: late)
            ], now: Self.clockRowsNow)
            let corpus = try await Corpus(storage: storage)
            try await corpus.ingest("Next chronological stamp.", sourceID: "next", now: Date(timeIntervalSince1970: 2))
            let rows = try await store.allChunks()
            let next = try #require(rows.first { $0.sourceID == "next" })
            #expect(next.hlc.physicalTime == 2000)
            #expect(next.hlc.logicalCount == 1)
            #expect(Set(rows.map { $0.hlc.packed }).count == rows.count)
        }
    }

    /// The open path hands a stored row with negative physical time to the seed
    /// rule, which drops it. The first stamp follows the largest remaining row,
    /// (mask40 - 5, 0), and is (mask40 - 5, 1). The seed-selection vector
    /// `negative_physical_row_skipped` pins the rule itself.
    @Test func negativePhysicalTypedRowIsDroppedOnOpen() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let mask40: Int64 = (1 << 40) - 1
            let next = try await stampAfterSeeding([
                HLC(physicalTime: -5, logicalCount: 0, nodeID: 1),
                HLC(physicalTime: mask40 - 5, logicalCount: 0, nodeID: 1)
            ])
            #expect(next == HLC(physicalTime: mask40 - 5, logicalCount: 1, nodeID: 1))
        }
    }

    /// A stored row at Int32.max logical seeds the clock as stored: the seed rule
    /// does not clamp the logical count to the 16-bit field. The next send at the
    /// same instant carries the generator's counter to (physical + 1, 0).
    @Test func int32MaxLogicalRowSeedsAndCarriesOnOpen() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let next = try await stampAfterSeeding([HLC(physicalTime: 1000, logicalCount: Int32.max, nodeID: 1)])
            #expect(next == HLC(physicalTime: 1001, logicalCount: 0, nodeID: 1))
        }
    }

    /// The seed reads the full-width `physical_time` and `logical_count` columns and
    /// never the packed `hlc` column. A row whose packed `hlc` cannot decode is still
    /// a stored stamp: it seeds the clock from its full-width columns and reads back
    /// as a chunk, because the chunk's HLC is built from those columns. Its packed
    /// text does not block the open.
    @Test func persistedRowWithUndecodablePackedHLCSeedsFromItsFullWidthColumns() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            try await storage.migrate(to: BundleStore.schemaDeclaration)
            let store = BundleStore(storage: storage)
            try await store.insert([
                Chunk(sourceID: "valid", startOffset: 0, length: 15, text: "valid timestamp",
                      hlc: HLC(physicalTime: 200, logicalCount: 3, nodeID: 1))
            ], now: Self.clockRowsNow)
            let corrupt = Chunk(sourceID: "corrupt", startOffset: 0, length: 13, text: "bad timestamp",
                                hlc: HLC(physicalTime: 300, logicalCount: 0, nodeID: 1))
            _ = try await storage.rowStore.insert(table: "chunks", values: [
                "id": .uuid(corrupt.id),
                "source_id": .text(corrupt.sourceID),
                "start_offset": .int(0),
                "length": .int(13),
                "text": .text(corrupt.text),
                "hlc": .text("not-an-hlc"),
                "metadata": .json(Data("{}".utf8)),
                "created_at": .timestamp(Date(timeIntervalSince1970: 0)),
                "physical_time": .int(300),
                "logical_count": .int(0),
                "node_id": .int(1)
            ])
            let corpus = try await Corpus(storage: storage)
            try await corpus.ingest("probe document", sourceID: "probe", now: Date(timeIntervalSince1970: 0.2))
            let probe = try await store.chunksForSource("probe")
            // The seed is (300, 0) from the full-width columns. The stamp at 200 ms continues it.
            #expect(probe.map(\.hlc) == [HLC(physicalTime: 300, logicalCount: 1, nodeID: 1)])
            #expect(try await store.allChunks().count == 3)
        }
    }
}
