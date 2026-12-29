import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
import Testing
@testable import CorpusKit

enum SchemaOpenFixture {
    static func scratchURL() -> URL {
        TestScratch.directory.appendingPathComponent("corpus-open-\(UUID().uuidString).sqlite")
    }

    static func storage(at url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
    }

    static func scratchStorage() throws -> SQLiteStorage {
        try storage(at: scratchURL())
    }

    static func lowerAttachedProfile(_ url: URL) throws -> Int32 {
        try DeclaredReadsGateTests().rawExecute(url,
            "UPDATE _storagekit_migrations SET version = version - 1 WHERE kit_id = 'CorpusKitAttached'")
    }

    static func openFrozenAttached(_ storage: any Storage) async throws {
        _ = try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: DenseTestSource([]), models: [.deterministic], frozen: true)
    }
}
