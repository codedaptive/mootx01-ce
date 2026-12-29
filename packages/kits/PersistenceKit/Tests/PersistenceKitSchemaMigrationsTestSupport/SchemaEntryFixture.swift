import PersistenceKit
import PersistenceKitSchemaMigrations
import Testing

package enum SchemaEntryFixture {
    package static let initial = SchemaDeclaration(kitID: "EntryKit", version: 1, tables: [])
    package static let added = TableDeclaration(name: "entry_rows", columns: [.uuid("id")], primaryKey: ["id"])
    package static let target = SchemaDeclaration(
        kitID: "EntryKit", version: 2, tables: [added],
        migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [.createTable(added)])]
    )

    package enum Entry: CaseIterable, Sendable {
        case open, migrate, ladder, openExisting, openExistingForUpgrade

        package func checkNoCreation(on storage: any Storage) async throws {
            let base = TableDeclaration(name: "entry_base", columns: [.uuid("id")], primaryKey: ["id"])
            let stored = self == .openExisting || self == .openExistingForUpgrade ? 2 : 1
            try await storage.open(schema: SchemaDeclaration(kitID: "EntryKit", version: stored, tables: [base]))
            let declaration = SchemaDeclaration(kitID: "EntryKit", version: 1, tables: [base, added], indices: [
                IndexDeclaration(name: "entry_base_index", table: "entry_base", columns: ["id"]),
                IndexDeclaration(name: "entry_rows_index", table: "entry_rows", columns: ["id"])
            ])
            switch self {
            case .open: try await storage.open(schema: declaration)
            case .migrate: try await storage.migrate(to: declaration)
            case .ladder: try await migrateSchema(of: storage, to: declaration, admission: mintSchemaUpgradeAdmission())
            case .openExisting, .openExistingForUpgrade:
                await #expect(throws: StorageError.schemaMismatch(expected: 1, actual: 2)) {
                    if self == .openExisting {
                        try await storage.openExisting(schema: declaration)
                    } else {
                        try await storage.openExistingForUpgrade(schema: declaration)
                    }
                }
            }
            #expect(try await storage.currentSchemaVersion(for: "EntryKit") == stored)
            #expect(try await !storage.tableExists("entry_rows"))
        }
    }

    package static func checkHop(_ storage: any Storage) async throws {
        try await storage.open(schema: initial)
        #expect(try await storage.currentSchemaVersion(for: "EntryKit") == 1)
        try await migrateSchema(of: storage, to: target, admission: mintSchemaUpgradeAdmission())
        #expect(try await storage.currentSchemaVersion(for: "EntryKit") == 2)
        #expect(try await storage.tableExists("entry_rows"))
        await storage.close()
    }
}
