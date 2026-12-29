import PersistenceKit
import PersistenceKitSchemaMigrations

func migrateUnrecordedSchema(
    of storage: any Storage, to schema: SchemaDeclaration, heldAt version: Int,
    admission: SchemaUpgradeAdmission?
) async throws {
    if try await storage.currentSchemaVersion(for: schema.kitID) == 0 {
        for table in schema.tables {
            guard try await storage.tableExists(table.name) else { continue }
            try await migrateSchema(
                of: storage, to: SchemaDeclaration(kitID: schema.kitID, version: version, tables: []),
                admission: admission)
            break
        }
    }
    try await migrateSchema(of: storage, to: schema, admission: admission)
}
