import ConvergenceKit
import ConvergenceKitFederation
import PersistenceKit
import PersistenceKitSchemaMigrations

public func upgradeConvergenceKitSchema(
    storage: any Storage, admission: SchemaUpgradeAdmission?
) async throws -> [ConvergenceKitSchemaUpgrade] {
    guard admission != nil else { throw SchemaUpgradeNotAdmitted() }
    var upgrades: [ConvergenceKitSchemaUpgrade] = []
    for declaration in [CKSideSchema.declaration, FederationStateActor.fedSyncSchemaDeclaration] {
        let stored = try await storage.currentSchemaVersion(for: declaration.kitID)
        guard stored != 0, stored < declaration.version else {
            upgrades.append(ConvergenceKitSchemaUpgrade(
                kitID: declaration.kitID, storedVersion: stored, reachedVersion: stored))
            continue
        }
        try await migrateSchema(of: storage, to: declaration, admission: admission)
        upgrades.append(ConvergenceKitSchemaUpgrade(
            kitID: declaration.kitID, storedVersion: stored, reachedVersion: declaration.version))
    }
    return upgrades
}
