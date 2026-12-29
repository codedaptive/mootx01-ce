import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

func requirePreferenceMigration(storage: any Storage, admission: SchemaUpgradeAdmission?) async throws {
    _ = try requireSchemaUpgradeAdmission(admission)
    do {
        try await EstateFormatStore(storage: storage).requireCurrent()
    } catch EstateFormatError.migrationRequired(_, let cause) {
        throw PreferenceTableMigrationError.migrationRequired(cause: cause)
    } catch EstateFormatError.unsupported(let found, let current) {
        throw PreferenceTableMigrationError.unsupportedFuture(found: found, current: current)
    }
}
