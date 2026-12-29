import GeniusLocusKit
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite

extension GLKMigrationCatalog {
    public static func upgradeStorage(
        _ storage: any Storage,
        admission: SchemaUpgradeAdmission?
    ) async throws -> GLKAdmittedEstate {
        _ = try requireSchemaUpgradeAdmission(admission)
        do {
            return GLKAdmittedEstate(admission: try await admit(storage: storage, offlineUpgrade: true))
        } catch GLKMigrationCatalogError.migrationRequired(.storageLayout) {
            try await upgradeLayout(under: storage, admission: admission)
            return GLKAdmittedEstate(admission: try await admit(storage: storage, offlineUpgrade: true))
        }
    }

    private static func upgradeLayout(
        under storage: any Storage, admission: SchemaUpgradeAdmission?
    ) async throws {
        switch storage {
        case let sqlite as SQLiteStorage:
            _ = try await upgradeStorageLayout(of: sqlite, admission: admission)
        case let postgres as PostgreSQLStorage:
            _ = try await upgradeStorageLayout(of: postgres, admission: admission)
        case let wrapper as DerivationSyncStorage:
            try await upgradeLayout(under: wrapper.base, admission: admission)
        default:
            break
        }
    }
}
