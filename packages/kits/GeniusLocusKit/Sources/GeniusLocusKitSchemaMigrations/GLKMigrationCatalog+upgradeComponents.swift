import CorpusKit
import CorpusKitProviders
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import SynapseKit

extension GLKMigrationCatalog {
    package static func upgradeComponents(
        on storage: any Storage, admission: SchemaUpgradeAdmission, adoptsMatrixRecords: Bool
    ) async throws {
        let otherKits = Set(CorpusSchemaProfile.attachedComponentDeclarations.map(\.kitID)).union([
            LocusKitSchema.schema.kitID, FactDerivationBindingStore.schemaDeclaration.kitID,
            FactCanonicalValueStore.schemaDeclaration.kitID, VectorStore.schemaDeclaration.kitID,
            VectorRepresentationClaims.schemaDeclaration.kitID, CorpusSchemaProfile.attachedDeclaration.kitID,
            WingLexiconStore.payloadSchemaDeclaration.kitID,
        ])
        for component in GeniusLocusKitSchema.componentDeclarations where !otherKits.contains(component.kitID) {
            if adoptsMatrixRecords, component.kitID == MatrixRecordStore.schemaDeclaration.kitID {
                try await migrateUnrecordedSchema(
                    of: storage, to: component, heldAt: component.version, admission: admission)
            } else {
                try await migrateSchema(of: storage, to: component, admission: admission)
            }
        }
        let composite = GeniusLocusKitSchema.estateSchemaDeclaration
        let stored = try await storage.currentSchemaVersion(for: composite.kitID)
        if stored > 0, stored < composite.version {
            try await migrateSchema(of: storage, to: composite, admission: admission)
        }
    }

    static func validateUnrecordedMatrixRecords(on storage: any Storage) async throws -> Bool {
        let matrix = MatrixRecordStore.schemaDeclaration
        guard try await storage.schemaLedgerVersion(for: matrix.kitID) == .version(0) else { return false }
        var missing: [String] = []
        for table in matrix.tables {
            if try await !storage.tableExists(table.name) { missing.append(table.name) }
        }
        guard missing.count < matrix.tables.count else { return false }
        if let name = missing.first {
            throw StorageError.constraintViolation(detail: "frozen schema is incomplete: \(name)")
        }
        try await storage.openExistingForUpgrade(
            schema: SchemaDeclaration(kitID: matrix.kitID, version: 0, tables: matrix.tables))
        return true
    }
}
