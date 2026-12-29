import Foundation
import PersistenceKit
import PersistenceKitSQLite
import CorpusKitTestSupport
@testable import CorpusKit

extension BM25LedgerIntegrationTests {
    func estate(hint: ResidencyHint, cap: Int) async throws -> (SQLiteStorage, InvertedIndexStore, ResidentMemoryLedger) {
        let url = TestScratch.directory.appendingPathComponent("ledger-\(UUID().uuidString).sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), residencyHint: hint))
        try await storage.migrate(to: InvertedIndexStore.schemaDeclaration)
        let ledger = ResidentMemoryLedger(budget: .bytes(cap), physicalMemoryBytes: 8192)
        let store = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        for (id, tokens) in [("a", ["common", "red"]), ("b", ["common", "red"]),
                             ("c", ["common", "blue"]), ("d", ["blue"])] {
            try await store.index(itemID: id, tokens: tokens)
        }
        return (storage, store, ledger)
    }

    func overlay(_ store: InvertedIndexStore) async throws {
        try await store.index(itemID: "e", tokens: ["common", "red"])
        try await store.index(itemID: "c", tokens: ["red", "blue"])
        try await store.remove(itemID: "d")
    }

    func engine(disk: Bool) async throws -> (CorpusContentEngine, SQLiteStorage) {
        let url = TestScratch.directory.appendingPathComponent("engine-ledger-\(UUID().uuidString).sqlite")
        let config = disk
            ? EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), residencyHint: .diskBacked)
            : EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5))
        let storage = try SQLiteStorage(configuration: config)
        try await migrateStandaloneProfile(storage)
        let documents = CorpusDocumentStore(storage: storage)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: documents, models: [.deterministic])
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        try await documents.put("red blue", id: "a", now: now)
        try await engine.indexContent(id: "a", now: now)
        return (engine, storage)
    }
}
