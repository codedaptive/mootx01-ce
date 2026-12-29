import Foundation
import GeniusLocusKit
import MootInstallerCore
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitSchemaMigrations

extension UpgradeCommand {
    func runPGStorageLayout(estate: EstateRecord, home: URL, admission: SchemaUpgradeAdmission) async throws {
        guard case let .postgresql(connectionString) = estate.backend else { return }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "PostgreSQL storage layout upgrade",
            daemon: .launchd(homeDirectory: home)
        ) {
            let storage = PostgreSQLStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .postgresql(connectionString: connectionString)))
            do {
                let moved = try await upgradeStorageLayout(of: storage, admission: admission).archivedRelations
                await storage.close()
                guard !moved.isEmpty else { return }
                print("  ✓ PostgreSQL estate-ID schemas: moved \(moved.count) relation(s) into \(PostgreSQLStorage.archiveSchemaName) (manifest \(PostgreSQLStorage.archiveManifestTableName)); nothing deleted")
                for relation in moved {
                    print("    \(relation.sourceSchema).\(relation.sourceName) -> \(PostgreSQLStorage.archiveSchemaName).\(relation.archivedName)")
                }
            } catch {
                await storage.close()
                print("  ✗ PostgreSQL storage layout upgrade failed: \(error)")
                throw error
            }
        }
    }
}
