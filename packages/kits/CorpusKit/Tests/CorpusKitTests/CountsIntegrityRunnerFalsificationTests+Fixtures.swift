// CountsIntegrityRunnerFalsificationTests fixtures shared by the split files of the suite declared in CountsIntegrityRunnerFalsificationTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitTestSupport

extension CountsIntegrityRunnerFalsificationTests {
    func openStore() async throws -> (any Storage, CorpusProviderCountsStore) {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(
                url: TestScratch.directory
                    .appendingPathComponent("corpuskit-integrity-\(UUID().uuidString).sqlite3"))))
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        return (storage, CorpusProviderCountsStore(storage: storage))
    }

    func seedCountsRow(_ store: CorpusProviderCountsStore,
                               _ rowStore: any RowStore,
                               counts: Data = Data([0x01])) async throws {
        try await store.upsert(
            PersistedCounts(
                modelID: modelID, modelVersion: modelVersion,
                counts: counts, documentCount: 1, vocabSize: 1, updatedAt: now),
            into: rowStore)
    }
}
