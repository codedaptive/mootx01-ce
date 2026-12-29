// EstateHLCClockTests: imports tests. The suite and its traits are declared in EstateHLCClockTests.swift.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import CorpusKit

extension EstateHLCClockTests {
    // The serial side runs on an InMemory estate and the sharded side on a SQLite
    // estate, because `ingestBatchImport` picks the body by backend.
    @Test func serialAndShardedImportsStampIdentically() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            // `ingestBatchImport` sends SQLite estates to the sharded body and every
            // other estate to the serial body, so the serial side is an InMemory estate.
            let serialStorage: any Storage = InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let shardedStorage: any Storage = try await runBlockingTestWork { try makeScratchStorage() }
            #expect(!(serialStorage is SQLiteStorage), "the serial side must take the serial body")
            #expect(shardedStorage is SQLiteStorage, "the sharded side must take the sharded body")
            for storage in [serialStorage, shardedStorage] {
                try await storage.migrate(to: BundleStore.schemaDeclaration)
                try await BundleStore(storage: storage).insert([
                    Chunk(sourceID: "seed", startOffset: 0, length: 4, text: "Seed",
                          hlc: HLC(physicalTime: 2000, logicalCount: 5, nodeID: 1))
                ], now: Self.clockRowsNow)
            }
            let serial = try await Corpus(storage: serialStorage)
            let sharded = try await Corpus(storage: shardedStorage)
            // 2,501 items: one more than the import worker slice (2,500), so the
            // sharded path stamps across two worker slices. Most items are one
            // short chunk, keeping the rows few; every 500th item (0, 500, ...,
            // 2,500, the last in the second slice) is three sentences of about
            // 470 characters each. Against the 800-character target with
            // 100-character overlap that is three chunks, so per-item runs of
            // stamps are compared too. Instants step every 1,000 items so both
            // ascending instants and same-instant logical runs are compared.
            // Light string work: built in this task, not on the CPU fixture queue.
            let filler = String(repeating: "word ", count: 90)
            let items: [(text: String, sourceID: String, now: Date)] = (0..<2_501).map { index in
                let text = index % 500 == 0
                    ? (1...3).map { "Import item \(index) sentence \($0) \(filler)end." }.joined(separator: " ")
                    : "Import item \(index)."
                return (text: text, sourceID: "import-\(index)",
                        now: Date(timeIntervalSince1970: Double(3 + index / 1_000)))
            }
            try await serial.ingestBatchImport(items)
            try await sharded.ingestBatchImport(items)
            // The two sides sit on different backends. The comparison holds across
            // them because it reads chunks back through BundleStore, which decodes
            // each row to a Chunk, and compares only the decoded ids and the packed
            // HLC integers, never the stored TypedValue forms the backends differ on.
            let left = try await BundleStore(storage: serialStorage).allChunks().sorted { $0.id.uuidString < $1.id.uuidString }
            let right = try await BundleStore(storage: shardedStorage).allChunks().sorted { $0.id.uuidString < $1.id.uuidString }
            // The seed row, 2,495 one-chunk items and six three-chunk items.
            let expectedRows = 1 + 2_495 + 6 * 3
            #expect(left.count == expectedRows)
            #expect(right.count == expectedRows)
            for long in stride(from: 0, through: 2_500, by: 500) {
                #expect(left.filter { $0.sourceID == "import-\(long)" }.count == 3, "import-\(long)")
            }
            #expect(left.map(\.id) == right.map(\.id))
            #expect(left.map { $0.hlc.packed } == right.map { $0.hlc.packed })
            #expect(Set(left.map { $0.hlc.packed }).count == left.count)
        }
    }

    @Test func concurrentCorporaUseOneSequence() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            let corpora = [try await Corpus(storage: storage), try await Corpus(storage: storage)]
            try await withThrowingTaskGroup(of: Void.self) { group in
                for index in 0..<12 {
                    let corpus = corpora[index % 2]
                    group.addTask {
                        try await corpus.ingest("Concurrent document \(index).", sourceID: "concurrent-\(index)", now: Date(timeIntervalSince1970: 1000))
                    }
                }
                try await group.waitForAll()
            }
            let rows = try await BundleStore(storage: storage).allChunks()
            #expect(rows.count == 12)
            #expect(Set(rows.map { $0.hlc.packed }).count == rows.count)
        }
    }
}
