import FactExtractionKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

public extension GLKMigrationCatalog {
    static func reprojectTemplateFacts(
        kit: GeniusLocusKit, handle: EstateHandle, admission: SchemaUpgradeAdmission?,
        library: FactTemplateLibrary
    ) async throws -> TemplateFactReprojectionReport {
        _ = try requireSchemaUpgradeAdmission(admission)
        return try await TemplateFactReprojection.run(storage: try await kit.migrationStorage(for: handle), library: library)
    }
}
