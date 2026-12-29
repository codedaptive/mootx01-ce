import PersistenceKit
import PersistenceKitPostgreSQL

extension PostgreSQLStorage {
    func runStorageLayoutHop() async throws -> StorageLayoutUpgradeReport {
        try await layoutWrite { conn in
            try await self.backend.runStorageLayoutHop(PostgreSQLLayoutHop(storage: self), connection: conn)
        }
    }
}
