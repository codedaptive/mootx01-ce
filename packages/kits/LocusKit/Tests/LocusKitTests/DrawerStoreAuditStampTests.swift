import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

@Suite struct DrawerStoreAuditStampTests {
    private func makeStore() async throws -> DrawerStore {
        try await DrawerStore(
            storage: AuditStampStorage(estateText: UUID().uuidString),
            hlc: HLCGenerator(nodeID: 42),
            frozen: true,
            now: TestInstant.now
        )
    }

    @Test func drawsAtSameMillisecondAreDistinctAndOrdered() async throws {
        let store = try await makeStore()
        let first = try await store.drawAuditStamp(nowMillis: 4_000_000_000_000)
        let second = try await store.drawAuditStamp(nowMillis: 4_000_000_000_000)

        #expect(first < second)
        #expect(first == HLC(physicalTime: 4_000_000_000_000, logicalCount: 0, nodeID: 42))
        #expect(second == HLC(physicalTime: 4_000_000_000_000, logicalCount: 1, nodeID: 42))
    }

    @Test func drawUsesTheStoresGeneratorNodeID() async throws {
        let store = try await makeStore()
        let stamp = try await store.drawAuditStamp(nowMillis: 4_000_000_000_000)

        #expect(stamp.nodeID == 42)
    }

    @Test func earlierNowStillDrawsAfterLastStamp() async throws {
        let store = try await makeStore()
        let first = try await store.drawAuditStamp(nowMillis: 4_000_000_000_000)
        let second = try await store.drawAuditStamp(nowMillis: 3_999_999_999_999)

        #expect(first < second)
        #expect(second == HLC(physicalTime: 4_000_000_000_000, logicalCount: 1, nodeID: 42))
    }
}

private enum AuditStampStorageError: Error {
    case unexpectedOperation
}

/// Each store gets an estate uuid of its own: the estate clock is shared per
/// uuid for the process, so one fixed uuid would carry one test's stamps into
/// the next.
private struct AuditStampStorage: Storage, RowStore {
    let estateText: String
    var configuration: EstateConfiguration { fatalError("configuration is not used") }
    var rowStore: any RowStore { self }
    var blobStore: any BlobStore { fatalError("blob store is not used") }
    var auditLog: any AuditLog { fatalError("audit log is not used") }
    var observer: any StorageObserver { fatalError("observer is not used") }

    func open(schema: SchemaDeclaration) async throws { throw AuditStampStorageError.unexpectedOperation }
    func openExisting(schema: SchemaDeclaration) async throws {}
    func close() async {}
    func currentSchemaVersion() async throws -> Int { 0 }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        kitID == LocusKitSchema.kitID ? LocusKitSchema.version : 0
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        throw AuditStampStorageError.unexpectedOperation
    }
    func migrate(to schema: SchemaDeclaration) async throws { throw AuditStampStorageError.unexpectedOperation }
    func transaction<T: Sendable>(
        isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T { throw AuditStampStorageError.unexpectedOperation }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        guard table == "manifest" else { throw AuditStampStorageError.unexpectedOperation }
        return [StorageRow(values: ["value": .text(estateText)])]
    }
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        throw AuditStampStorageError.unexpectedOperation
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        throw AuditStampStorageError.unexpectedOperation
    }
    func update(table: String, values: [String: TypedValue], where: StoragePredicate) async throws -> Int {
        throw AuditStampStorageError.unexpectedOperation
    }
    func delete(table: String, where: StoragePredicate) async throws -> Int {
        throw AuditStampStorageError.unexpectedOperation
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        throw AuditStampStorageError.unexpectedOperation
    }
}
