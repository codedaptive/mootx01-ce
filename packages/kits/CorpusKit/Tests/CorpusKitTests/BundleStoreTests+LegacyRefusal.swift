// BundleStoreTests: legacy refusal tests. The suite and its traits are declared in BundleStoreTests.swift.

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
    @Test func freshStoreOpensAtVersion5() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            try await storage.migrate(to: BundleStore.schemaDeclaration)
            #expect(try await storage.currentSchemaVersion(for: "CorpusKit") == 5)
            try await storage.migrate(to: CorpusErasureStore.schemaDeclaration)
            let stamp = HLC(physicalTime: 1_762_300_800_000, logicalCount: 7, nodeID: 1)
            let chunk = Chunk(sourceID: "fresh", startOffset: 0, length: 5, text: "fresh", hlc: stamp)
            let store = BundleStore(storage: storage)
            try await store.insert([chunk], now: Self.storeRowsNow)
            #expect(try await store.get(id: chunk.id)?.hlc == stamp)
        }
    }
}
