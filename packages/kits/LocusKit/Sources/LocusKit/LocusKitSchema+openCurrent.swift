import PersistenceKit

extension LocusKitSchema {
    @discardableResult
    public static func openCurrent(_ storage: any Storage, frozen: Bool = false) async throws -> Bool {
        let stored = try await storage.currentSchemaVersion(for: kitID)
        if stored < version {
            guard stored == 0, !frozen, try await storage.hasNoTables() else {
                throw LocusKitError.migrationRequired(stored: stored, required: version)
            }
        }
        if frozen {
            try await storage.openExisting(schema: schema)
        } else {
            try await storage.open(schema: schema)
        }
        return stored == 0
    }
}
