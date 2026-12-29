// codechi:test zut
import PersistenceKit

struct HookedStorage: Storage {
    let inner: any Storage
    let hook: HookedRows.Hook
    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { HookedRows(base: inner.rowStore, hook: hook) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await inner.openExistingForUpgrade(schema: schema)
    }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func databaseHasUserTables() async throws -> Bool { try await inner.databaseHasUserTables() }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}
