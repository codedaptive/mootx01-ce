import PersistenceKit

package enum OpenSnapshot {
    package static func snapshot(_ storage: any Storage) async throws -> SchemaSnapshot {
        let declarations = SchemaOpener.allCases.flatMap(\.declarations)
        var snapshot = SchemaSnapshot()
        for kitID in declarations.map(\.kitID) + ["VectorKit", "VectorKitClaims"] {
            snapshot.versions[kitID] = try await storage.currentSchemaVersion(for: kitID)
        }
        for table in Set(declarations.flatMap { $0.tables.map(\.name) }) {
            if try await storage.tableExists(table) { snapshot.tables.insert(table) }
        }
        return snapshot
    }
}
