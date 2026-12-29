import PersistenceKit
import Testing

package func checkSchemaFirewall<Snapshot: Equatable>(
    _ storage: any Storage, snapshot: () async throws -> Snapshot
) async throws {
    let base = TableDeclaration(name: "base", columns: [.text("id")], primaryKey: ["id"])
    let extra = TableDeclaration(name: "extra", columns: [.text("id")], primaryKey: ["id"])
    try await storage.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [base]))
    let before = try await snapshot()
    let refusal = StorageError.frozenSchemaRequiresMigration(kitID: "k", storedVersion: 1, declaredVersion: 2)
    let dropsBase = SchemaDeclaration(kitID: "k", version: 2, tables: [base], migrations: [
        Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "base")])
    ])
    await #expect(throws: refusal) { try await storage.open(schema: dropsBase) }
    #expect(try await snapshot() == before)
    await #expect(throws: refusal) { try await storage.migrate(to: dropsBase) }
    #expect(try await snapshot() == before)
    #expect(try await storage.tableExists("base"))
    #expect(try await storage.currentSchemaVersion(for: "k") == 1)
    let current = SchemaDeclaration(kitID: "k", version: 1, tables: [base, extra], indices: [
        IndexDeclaration(name: "base_index", table: "base", columns: ["id"])
    ], migrations: [Migration(fromVersion: 0, toVersion: 1, operations: [
        .custom(sqlite: "DROP TABLE extra", postgresql: "DROP TABLE extra")
    ])])
    try await storage.open(schema: current)
    try await storage.migrate(to: current)
    #expect(try await storage.tableExists("extra") == false)
    #expect(try await snapshot() == before)
    try await storage.open(schema: SchemaDeclaration(kitID: "second", version: 2, tables: [extra], indices: [
        IndexDeclaration(name: "extra_index", table: "extra", columns: ["id"])
    ], migrations: [Migration(fromVersion: 0, toVersion: 2, operations: [
        .custom(sqlite: "DROP TABLE extra", postgresql: "DROP TABLE extra")
    ])]))
    #expect(try await storage.tableExists("extra"))
    #expect(try await storage.currentSchemaVersion(for: "second") == 2)
    #expect(try await storage.currentSchemaVersion(for: "k") == 1)
    await storage.close()
}
