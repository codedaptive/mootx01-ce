import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Synchronization

func databaseBytes(_ storage: SQLiteStorage) throws -> [Data] {
    guard case let .sqlite(url, _) = storage.configuration.backend else { throw LedgerProbe.UnexpectedCall() }
    let wal = URL(fileURLWithPath: url.path + "-wal")
    return try [Data(contentsOf: url), FileManager.default.fileExists(atPath: wal.path) ? Data(contentsOf: wal) : Data()]
}

final class LedgerProbe: Storage {
    init(inner: any Storage) { self.inner = inner }
    struct UnexpectedCall: Error {}
    let inner: any Storage
    let rowCalls = Mutex(0)
    let ledgerReads = Mutex(0)

    var configuration: EstateConfiguration { inner.configuration }
    var encryptionPending: Bool { inner.encryptionPending }
    var rowStore: any RowStore {
        rowCalls.withLock { $0 += 1 }
        return inner.rowStore
    }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }

    func currentSchemaVersion(for kitID: String) async throws -> Int {
        ledgerReads.withLock { $0 += 1 }
        return try await inner.currentSchemaVersion(for: kitID)
    }

    func open(schema: SchemaDeclaration) async throws { throw UnexpectedCall() }
    func openExisting(schema: SchemaDeclaration) async throws { throw UnexpectedCall() }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { throw UnexpectedCall() }
    func tableExists(_ name: String) async throws -> Bool { throw UnexpectedCall() }
    func auditTableExists() async throws -> Bool { throw UnexpectedCall() }
    func hasNoTables() async throws -> Bool { throw UnexpectedCall() }
    func databaseHasUserTables() async throws -> Bool { throw UnexpectedCall() }
    func close() async {}
    func transaction<T: Sendable>(
        isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T { throw UnexpectedCall() }
    func currentSchemaVersion() async throws -> Int { throw UnexpectedCall() }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { throw UnexpectedCall() }
    func renameSchemaKit(from: String, to: String) async throws -> SchemaKitRenameOutcome { throw UnexpectedCall() }
    func upgradeStorageLayout() async throws { throw UnexpectedCall() }
    func migrate(to schema: SchemaDeclaration) async throws { throw UnexpectedCall() }
    func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T { throw UnexpectedCall() }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        throw UnexpectedCall()
    }
    func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions, _ body: @Sendable () async throws -> T
    ) async throws -> T { throw UnexpectedCall() }
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T { throw UnexpectedCall() }
    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult { throw UnexpectedCall() }
}
