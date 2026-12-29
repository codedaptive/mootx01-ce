import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations
import QueueKit

extension UpgradeCommand {
    static func estateUpgradeQueue(
        configuration: EstateConfiguration, admission: SchemaUpgradeAdmission
    ) async throws -> (queue: QueueKit, storage: SQLiteStorage) {
        let storage = try SQLiteStorage(configuration: configuration.queueSibling(filename: "queue.sqlite"))
        do {
            _ = try await upgradeStorageLayout(of: storage, admission: admission)
            try await PersistenceKitBackend.openSchema(on: storage)
        } catch {
            await storage.close()
            throw error
        }
        return (QueueKit(backend: PersistenceKitBackend(storage: storage)), storage)
    }
}
