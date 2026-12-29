import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

public func upgradeLocusKitSchema(
    storage: any Storage,
    admission: SchemaUpgradeAdmission?,
    resolveForeignKey: any KGFactForeignKeyResolver,
    through targetVersion: Int = LocusKitSchema.version
) async throws -> LocusKitSchemaUpgradeReport {
    guard let admission else { throw SchemaUpgradeNotAdmitted() }
    guard (19...LocusKitSchema.version).contains(targetVersion) else {
        throw LocusKitError.notSupported("LocusKit schema upgrade target \(targetVersion) is not a ladder version")
    }
    let stored = try await storage.currentSchemaVersion(for: LocusKitSchema.kitID)
    let unchanged = LocusKitSchemaUpgradeReport(storedVersion: stored, reachedVersion: stored,
        hopsApplied: [], identityBackfill: nil)
    switch LocusKitSchema.upgradePath(storedVersion: stored) {
    case .fresh where try await storage.hasNoTables(): return unchanged
    case .fresh, .unsupported:
        throw LocusKitError.notSupported("LocusKit schema \(stored) has no upgrade path")
    case .current: return unchanged
    case .upgrade: break
    }
    guard stored < targetVersion else { return unchanged }
    var identity: KGFactIdentityBackfillReport?
    if stored == LocusKitSchema.supportedUpgradeFloor {
        if case .postgresql = storage.configuration.backend {
            throw LocusKitError.notSupported(
                "LocusKit schema 10 cannot be upgraded on PostgreSQL: migrateSchema does not join the upgrade transaction")
        }
        identity = try await storage.transaction(isolation: .serializable) { txn in
            try await migrateSchema(of: storage, to: upgradeDeclaration(through: 19), admission: admission)
            return try await KGFactIdentityBackfill.run(rows: txn.rowStore, resolveForeignKey: resolveForeignKey)
        }
    }
    if targetVersion > 19 {
        try await migrateSchema(of: storage, to: upgradeDeclaration(through: targetVersion), admission: admission)
    }
    return LocusKitSchemaUpgradeReport(storedVersion: stored, reachedVersion: targetVersion,
        hopsApplied: locusKitSchemaLadder.map(\.toVersion).filter { stored < $0 && $0 <= targetVersion },
        identityBackfill: identity)
}
