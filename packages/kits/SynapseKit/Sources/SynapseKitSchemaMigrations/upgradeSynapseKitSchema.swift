import PersistenceKit
import PersistenceKitSchemaMigrations
import SynapseKit

public func upgradeSynapseKitSchema(
    storage: any Storage, admission: SchemaUpgradeAdmission?
) async throws -> SynapseKitSchemaUpgradeReport {
    guard let admission else { throw SchemaUpgradeNotAdmitted() }
    func upgrade(_ schema: SchemaDeclaration) async throws -> SynapseKitDeclarationUpgrade {
        let stored = try await storage.currentSchemaVersion(for: schema.kitID)
        let unchanged = SynapseKitDeclarationUpgrade(kitID: schema.kitID, storedVersion: stored, reachedVersion: stored)
        guard stored != schema.version else { return unchanged }
        if stored == 0 {
            var present = false
            for table in schema.tables where try await storage.tableExists(table.name) {
                present = true
                break
            }
            guard present else { return unchanged }
        }
        try await migrateSchema(of: storage, to: schema, admission: admission)
        return SynapseKitDeclarationUpgrade(
            kitID: schema.kitID, storedVersion: stored,
            reachedVersion: try await storage.currentSchemaVersion(for: schema.kitID))
    }

    try await VectorStore.prepareSchemaLedger(storage: storage)
    try await VectorRepresentationClaims.prepareSchemaLedger(storage: storage)
    do {
        return try await SynapseKitSchemaUpgradeReport(
            vectorStore: upgrade(VectorStore.schemaDeclaration),
            claims: upgrade(VectorRepresentationClaims.schemaDeclaration))
    } catch let error as StorageError {
        throw SynapseKitError.schemaStoreFailed(error)
    }
}
