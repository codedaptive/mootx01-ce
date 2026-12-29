import PersistenceKit

actor BackendlessStorage: Storage {
    private var version = 0
    nonisolated var configuration: EstateConfiguration { fatalError() }
    nonisolated var rowStore: any RowStore { fatalError() }
    nonisolated var blobStore: any BlobStore { fatalError() }
    nonisolated var auditLog: any AuditLog { fatalError() }
    nonisolated var observer: any StorageObserver { fatalError() }

    func open(schema: SchemaDeclaration) async throws { version = schema.version }
    func close() async {}
    func currentSchemaVersion() async throws -> Int { version }
    func currentSchemaVersion(for kitID: String) async throws -> Int { version }
    func migrate(to schema: SchemaDeclaration) async throws { version = schema.version }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        fatalError()
    }
    func transaction<T: Sendable>(
        isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T { fatalError() }
}
