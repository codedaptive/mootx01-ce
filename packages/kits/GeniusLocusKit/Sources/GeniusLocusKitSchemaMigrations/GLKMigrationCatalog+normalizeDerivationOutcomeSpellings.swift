import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

public extension GLKMigrationCatalog {
    static func normalizeDerivationOutcomeSpellings(
        kit: GeniusLocusKit, handle: EstateHandle, admission: SchemaUpgradeAdmission?
    ) async throws -> DerivationOutcomeSpellingReport {
        _ = try requireSchemaUpgradeAdmission(admission)
        return try await DerivationOutcomeSpellingBackfill.run(storage: try await kit.migrationStorage(for: handle))
    }
}
