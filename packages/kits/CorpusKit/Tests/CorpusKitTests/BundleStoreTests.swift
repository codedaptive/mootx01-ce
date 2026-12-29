// Unit tests for BundleStore, on SQLite scratch storage and on InMemory estates.
//
// INTELLECTUS LOCK: All tests that call store.insert (which emits
// corpuskit.ingest.* metrics via BundleStore.insert) hold
// GlobalTestLock.shared for their entire duration. This prevents
// concurrent telemetry tests from seeing spurious emissions in their
// capturing sinks.
//
// The @Suite(.serialized) on this suite serialises tests within the
// suite; GlobalTestLock prevents interleaving with the telemetry
// suite's emit-path tests across suites.

import CorpusKitTestSupport
import Testing
import Foundation
import SubstrateTypes
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import PersistenceKitSQLite
import SQLite3

@Suite("BundleStore", .serialized, .scratchDirectory)
struct BundleStoreTests {
    @Test func insertAndGet() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
            let chunk = makeChunk("hello world")
            try await store.insert([chunk], now: Self.storeRowsNow)
            let fetched = try await store.get(id: chunk.id)
            #expect(fetched?.text == "hello world")
            #expect(fetched?.sourceID == "doc-A")
        }
    }

    @Test func getMany() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
            let chunks = (0..<5).map { makeChunk("chunk \($0)") }
            try await store.insert(chunks, now: Self.storeRowsNow)
            let ids = chunks.map { $0.id }
            let fetched = try await store.getMany(ids: ids)
            #expect(fetched.count == 5)
        }
    }

    @Test func getManySpansMoreIdsThanOneStatementBinds() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeInMemoryStore()
            // 901 ids crosses InList.chunkSize (900); a repeated id must
            // still return its chunk once.
            let chunks = (0..<901).map { makeChunk("chunk \($0)") }
            try await store.insert(chunks, now: Self.storeRowsNow)
            let ids = chunks.map { $0.id } + [chunks[0].id]
            let fetched = try await store.getMany(ids: ids)
            #expect(fetched.count == 901)
            #expect(Set(fetched.map { $0.id }) == Set(chunks.map { $0.id }))
        }
    }

    @Test func activeChunksSkipsMoreSuppressedSourcesThanOneListBinds() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeInMemoryStore()
            // 901 suppressed sources cross InList.chunkSize (900). Live rows
            // lie on both pages, so the bounded and exhaustive reads must retain
            // HLC order while excluding the suppressed rows.
            var chunks: [Chunk] = []
            for i in 0..<1_001 {
                let live = i % 2 == 1 && !(100..<900).contains(i)
                chunks.append(Chunk(
                    sourceID: live ? "live-\(i)" : "removed-\(i)",
                    startOffset: 0, length: 1, text: "c\(i)",
                    hlc: HLC(physicalTime: Int64(1_000 + i), logicalCount: 0, nodeID: 1)))
            }
            try await store.insert(chunks, now: Self.storeRowsNow)
            let removed = Set(chunks.filter { $0.sourceID.hasPrefix("removed-") }.map(\.sourceID))
            #expect(removed.count == 901)
            let live = try await store.activeChunks(limit: 5, excludingSourceIDs: removed)
            #expect(live.map(\.text) == ["c1", "c3", "c5", "c7", "c9"])
            let all = try await store.activeChunks(limit: 5_000, excludingSourceIDs: removed)
            #expect(all.count == 100)
            #expect(all.allSatisfy { $0.sourceID.hasPrefix("live-") })
        }
    }

    /// G2: chunks on both sides of 2^40 ms (2004-11-03) and of 2^41 ms (2039-09-07) page in
    /// physical order, on SQLite and on InMemory. The 40-bit packed physical field wraps at
    /// every multiple of 2^40, so an order read from the packed `hlc` column puts the rows
    /// past a boundary first. The rows are written out of order, and both read branches are
    /// checked: the bounded branch (no excluded sources) and the paged branch (more excluded
    /// sources than one IN-list binds).
    @Test func chunksEitherSideOfThePhysicalBoundaryPageInPhysicalOrder() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let backends: [(label: String, storage: any Storage)] = [
                ("sqlite", try await runBlockingTestWork { try makeScratchStorage() }),
                ("inmemory", InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
            ]
            // One name per physical time, 100 ms apart. 2^40 ms is 1_099_511_627_776 and 2^41 ms is
            // 2_199_023_255_552: each boundary has one stamp below it and two above it.
            let ordered: [(name: String, physical: Int64)] = [
                ("c700", 1_099_511_627_700),
                ("c800", 1_099_511_627_800),
                ("c900", 1_099_511_627_900),
                ("d500", 2_199_023_255_500),
                ("d600", 2_199_023_255_600),
                ("d700", 2_199_023_255_700)
            ]
            let expected = ordered.map(\.name)
            for (label, storage) in backends {
                try await storage.migrate(to: BundleStore.schemaDeclaration)
                try await storage.migrate(to: CorpusErasureStore.schemaDeclaration)
                let store = BundleStore(storage: storage)
                let written = [ordered[5], ordered[0], ordered[3], ordered[2], ordered[4], ordered[1]].map { item in
                    Chunk(sourceID: item.name, startOffset: 0, length: 1, text: item.name,
                          hlc: HLC(physicalTime: item.physical, logicalCount: 0, nodeID: 1))
                }
                try await store.insert(written, now: Self.storeRowsNow)
                let all = try await store.allChunks().map(\.sourceID)
                #expect(all == expected, "\(label) allChunks: \(all)")
                let bounded = try await store.activeChunks(limit: 10, excludingSourceIDs: [])
                #expect(bounded.map(\.sourceID) == expected, "\(label) bounded branch: \(bounded.map(\.sourceID))")
                // 901 excluded sources is more than InList.chunkSize (900): the paged branch.
                let excluded = Set((0..<901).map { "absent-\($0)" })
                let paged = try await store.activeChunks(limit: 10, excludingSourceIDs: excluded)
                #expect(paged.map(\.sourceID) == expected, "\(label) paged branch: \(paged.map(\.sourceID))")
            }
        }
    }

    @Test func chunksForSource() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
            let chunks = (0..<3).map { makeChunk("chunk \($0)") }
            try await store.insert(chunks, now: Self.storeRowsNow)
            let forDoc = try await store.chunksForSource("doc-A")
            #expect(forDoc.count == 3)
        }
    }

    @Test func metadataRoundtrip() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
            let c = Chunk(
                sourceID: "doc-B",
                startOffset: 0,
                length: 5,
                text: "hello",
                hlc: HLC(physicalTime: 100, logicalCount: 0, nodeID: 1),
                metadata: ["author": "bob", "topic": "test"]
            )
            try await store.insert([c], now: Self.storeRowsNow)
            let fetched = try await store.get(id: c.id)
            #expect(fetched?.metadata["author"] == "bob")
            #expect(fetched?.metadata["topic"] == "test")
        }
    }

    /// G8: `insert(_:now:)` stamps `created_at` with the instant the caller passes, read
    /// back from the stored row on SQLite and on InMemory. The instant is in 2023, so
    /// a wall-clock stamp cannot match it.
    @Test func insertStampsCreatedAtWithTheGivenInstant() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let backends: [(label: String, storage: any Storage)] = [
                ("sqlite", try makeScratchStorage()),
                ("inmemory", InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
            ]
            for (label, storage) in backends {
                try await storage.migrate(to: BundleStore.schemaDeclaration)
                try await storage.migrate(to: CorpusErasureStore.schemaDeclaration)
                let chunk = Chunk(sourceID: "created-at", startOffset: 0, length: 5, text: "dated",
                                  hlc: HLC(physicalTime: 100, logicalCount: 0, nodeID: 1))
                try await BundleStore(storage: storage).insert([chunk], now: Self.storeRowsNow)
                let rows = try await storage.rowStore.query(
                    table: "chunks", where: .eq(Column(table: "chunks", name: "id"), .uuid(chunk.id)),
                    orderBy: [], limit: nil, offset: nil)
                #expect(rows.first?["created_at"] == .timestamp(Self.storeRowsNow),
                        "\(label): created_at was \(String(describing: rows.first?["created_at"]))")
            }
        }
    }

    @Test func reinsertSameIDIsIdempotentNoOp() async throws {
        // The chunks table is append-only and content-addressed by id.
        // Re-inserting a chunk with an id already present is a no-op,
        // not an error: the first write wins and the duplicate is
        // silently dropped. This is the invariant the sync layer's
        // .appendOnly conflict policy relies on.
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
            let c = makeChunk("original text")
            try await store.insert([c], now: Self.storeRowsNow)

            let dup = Chunk(
                id: c.id,
                sourceID: "doc-A",
                startOffset: 0,
                length: 12,
                text: "changed text",
                hlc: HLC(physicalTime: 200, logicalCount: 0, nodeID: 1)
            )
            // Must not throw, and must not mutate the stored row.
            try await store.insert([dup], now: Self.storeRowsNow)

            let fetched = try await store.get(id: c.id)
            #expect(fetched?.text == "original text")
            let n = try await store.count()
            #expect(n == 1)
        }
    }

    @Test func count() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
            let chunks = (0..<7).map { makeChunk("c\($0)") }
            try await store.insert(chunks, now: Self.storeRowsNow)
            let n = try await store.count()
            #expect(n == 7)
        }
    }
}
