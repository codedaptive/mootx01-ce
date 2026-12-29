import PersistenceKit
import PersistenceKitConformance
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport

extension PostgreSQLStorage {
    func seedLegacy(version: Int, create: String = openExistingCreateLegacy, seed: String = openExistingSeedLegacy) async throws {
        try await open(schema: openExistingLegacySchema(version: version, tables: []))
        try await executeFixtureSQL([create, seed])
    }
}
