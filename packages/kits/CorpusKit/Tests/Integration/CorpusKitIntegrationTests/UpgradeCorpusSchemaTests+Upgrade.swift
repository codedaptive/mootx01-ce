import CorpusKit
import CorpusKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations

extension UpgradeCorpusSchemaTests {
    func upgrade(_ storage: any Storage, now: Date = Self.storeRowsNow) async throws {
        try await upgradeCorpusSchema(
            storage: storage, admission: mintSchemaUpgradeAdmission(), queue: makeUpgradeQueue(),
            models: [.deterministic], now: now)
    }
}
