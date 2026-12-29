import PersistenceKit

struct StorageDefaultsStub: Storage {
    var configuration: EstateConfiguration { fatalError() }
    var rowStore: any RowStore { fatalError() }
    var blobStore: any BlobStore { fatalError() }
    var auditLog: any AuditLog { fatalError() }
    var observer: any StorageObserver { fatalError() }

    func open(schema: SchemaDeclaration) async throws { fatalError() }
    func close() async { fatalError() }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T { fatalError() }
    func currentSchemaVersion() async throws -> Int { fatalError() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { fatalError() }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome { fatalError() }
    func migrate(to schema: SchemaDeclaration) async throws { fatalError() }
}
