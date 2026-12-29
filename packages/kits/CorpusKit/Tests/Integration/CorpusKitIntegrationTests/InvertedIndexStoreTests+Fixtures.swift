import PersistenceKit
import PersistenceKitSQLite
import CorpusKitTestSupport
@testable import CorpusKit

extension InvertedIndexStoreTests {
    func makeStore() async throws -> (any Storage, InvertedIndexStore) {
        let storage = try makeScratchStorage()
        try await storage.open(schema: InvertedIndexStore.schemaDeclaration)
        let store = try await InvertedIndexStore.openForStorage(storage: storage)
        try await store.open()
        return (storage, store)
    }
}
