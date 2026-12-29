import PersistenceKit
import PersistenceKitConformance
import PersistenceKitSQLite

extension SQLiteStorage {
    func seedLegacy(version: Int, create: String = openExistingCreateLegacy, seed: String = openExistingSeedLegacy) async throws {
        try await open(schema: openExistingLegacySchema(version: version, tables: []))
        try await executeFixtureSQL([create, seed])
    }

    func executeFixtureSQL(_ statements: [String]) async throws {
        let connection = await backend.connection
        for sql in statements { try connection.exec(sql) }
    }
}
