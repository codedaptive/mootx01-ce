import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

public extension GLKMigrationCatalog {
    static func convergeCanonicalPayloads(
        kit: GeniusLocusKit, handle: EstateHandle, admission: SchemaUpgradeAdmission?
    ) async throws -> CanonicalPayloadConvergenceReport {
        _ = try requireSchemaUpgradeAdmission(admission)
        return try await CanonicalPayloadConvergence.run(storage: try await kit.migrationStorage(for: handle))
    }
}
