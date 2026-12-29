import PersistenceKit
import Testing

package enum KitAdmissionCase: Sendable, CaseIterable {
    case newKitCreates, tablesWithoutRowRefuses, higherVersionRefuses, openExistingNeverCreates

    package static let rows: [(KitAdmissionCase, Bool)] = allCases.flatMap { scenario in
        scenario == .openExistingNeverCreates ? [(scenario, false)] : [(scenario, false), (scenario, true)]
    }

    package func check(_ storage: any Storage, migrate: Bool) async throws {
        let owned = TableDeclaration(name: "owned", columns: [.text("id")], primaryKey: ["id"])
        let fresh = TableDeclaration(name: "fresh", columns: [.text("id")], primaryKey: ["id"])
        try await storage.open(schema: SchemaDeclaration(kitID: "owner", version: 3, tables: [owned]))
        let kit = self == .higherVersionRefuses ? "owner" : "other"
        let schema = SchemaDeclaration(kitID: kit, version: 2, tables: self == .tablesWithoutRowRefuses ? [fresh, owned] : [fresh])
        func apply() async throws {
            if migrate { try await storage.migrate(to: schema) } else { try await storage.open(schema: schema) }
        }
        switch self {
        case .newKitCreates:
            try await apply()
        case .tablesWithoutRowRefuses:
            await #expect(throws: StorageError.frozenSchemaRequiresMigration(kitID: kit, storedVersion: 0, declaredVersion: 2)) { try await apply() }
        case .higherVersionRefuses:
            await #expect(throws: StorageError.schemaMismatch(expected: 2, actual: 3)) { try await apply() }
        case .openExistingNeverCreates:
            await #expect(throws: StorageError.frozenSchemaRequiresMigration(kitID: "other", storedVersion: 0, declaredVersion: 2)) {
                try await storage.openExisting(schema: schema)
            }
        }
        #expect(try await storage.currentSchemaVersion(for: "owner") == 3)
        #expect(try await storage.currentSchemaVersion(for: "other") == (self == .newKitCreates ? 2 : 0))
        #expect(try await storage.tableExists("fresh") == (self == .newKitCreates))
        #expect(try await storage.tableExists("owned"))
    }
}
