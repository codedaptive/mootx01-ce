// BundleStore list reads whose id or source lists cross InList.chunkSize (900),
// on an on-disk SQLite store.

import CorpusKitTestSupport
import Testing
import Foundation
import SubstrateTypes
import CorpusKit
import PersistenceKit
import PersistenceKitSQLite

/// The instant every fixture insert is given. `created_at` takes it, and no stamp
/// in these tests depends on it.
private let storeRowsNow = Date(timeIntervalSince1970: 1_700_000_000)

@Suite("BundleStore list binds on SQLite", .serialized, .scratchDirectory)
struct BundleStoreSQLiteListBindTests {

    func makeStore() async throws -> BundleStore {
        let storage = try makeScratchStorage()
        try await storage.open(schema: BundleStore.schemaDeclaration)
        try await storage.migrate(to: CorpusErasureStore.schemaDeclaration)
        return BundleStore(storage: storage)
    }

    func makeChunk(_ text: String) -> Chunk {
        Chunk(
            sourceID: "doc-A",
            startOffset: 0,
            length: text.count,
            text: text,
            hlc: HLC(physicalTime: 100, logicalCount: 0, nodeID: 1)
        )
    }

    @Test func getManySpansMoreIdsThanOneStatementBindsOnSQLite() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
            // 901 ids crosses InList.chunkSize (900); a repeated id must
            // still return its chunk once.
            let chunks = (0..<901).map { makeChunk("chunk \($0)") }
            try await store.insert(chunks, now: storeRowsNow)
            let ids = chunks.map { $0.id } + [chunks[0].id]
            let fetched = try await store.getMany(ids: ids)
            #expect(fetched.count == 901)
            #expect(Set(fetched.map { $0.id }) == Set(chunks.map { $0.id }))
        }
    }

    @Test func activeChunksSkipsMoreSuppressedSourcesThanOneListBindsOnSQLite() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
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
            try await store.insert(chunks, now: storeRowsNow)
            let removed = Set(chunks.filter { $0.sourceID.hasPrefix("removed-") }.map(\.sourceID))
            #expect(removed.count == 901)
            let live = try await store.activeChunks(limit: 5, excludingSourceIDs: removed)
            #expect(live.map(\.text) == ["c1", "c3", "c5", "c7", "c9"])
            let all = try await store.activeChunks(limit: 5_000, excludingSourceIDs: removed)
            #expect(all.count == 100)
            #expect(all.allSatisfy { $0.sourceID.hasPrefix("live-") })
        }
    }
}
