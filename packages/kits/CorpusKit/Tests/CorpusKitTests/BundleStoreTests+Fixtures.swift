// BundleStoreTests fixtures shared by the split files of the suite declared in BundleStoreTests.swift.

import CorpusKitTestSupport
import Testing
import Foundation
import SubstrateTypes
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import PersistenceKitSQLite
import SQLite3

extension BundleStoreTests {
    func makeStore() async throws -> BundleStore {
        let storage = try makeScratchStorage()
        try await storage.open(schema: BundleStore.schemaDeclaration)
        try await storage.migrate(to: CorpusErasureStore.schemaDeclaration)
        return BundleStore(storage: storage)
    }

    /// The instant every fixture insert is given. `created_at` takes it, and no stamp
    /// in these tests depends on it.
    static let storeRowsNow = Date(timeIntervalSince1970: 1_700_000_000)

    func makeInMemoryStore() async throws -> BundleStore {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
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
}
