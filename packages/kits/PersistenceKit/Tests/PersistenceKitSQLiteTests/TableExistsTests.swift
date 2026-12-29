import PersistenceKitSQLiteTestSupport

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing

@Suite(.persistenceScratchDirectory)
struct TableExistsSQLiteTests {

    @Test func presentDeclaredTableIsTrue() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: tableExistsTxSchema())
        let present = try await storage.tableExists("t")
        #expect(present)
        await storage.close()
    }

    @Test func absentNameIsFalse() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: tableExistsTxSchema())
        let absent = try await storage.tableExists("nope")
        #expect(!absent)
        await storage.close()
    }

    @Test func indexNameIsFalse() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage = try makePlaintextSQLiteStorage(url)
        try await storage.open(schema: tableExistsTxSchema(indices: [
            IndexDeclaration(name: "ix_t_n", table: "t", columns: ["n"]),
        ]))
        let kind = try catalogType(named: "ix_t_n", at: url)
        #expect(kind == "index", "the index must exist for the check to mean anything; catalog type \(kind ?? "none")")
        let index = try await storage.tableExists("ix_t_n")
        #expect(!index)
        await storage.close()
    }

    @Test func nameIsCaseFoldedOnSQLite() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: tableExistsTxSchema())
        let folded = try await storage.tableExists("T")
        #expect(folded)
        await storage.close()
    }

    @Test func invalidIdentifiersThrowInvalidIdentifier() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: tableExistsTxSchema())
        for name in ["a.b", "", "x;--"] {
            let error = await thrownStorageError { _ = try await storage.tableExists(name) }
            #expect(error == StorageError.invalidIdentifier(name: name), "name \(name)")
        }
        await storage.close()
    }

    @Test func reservedPrefixIsRefusedInAnyASCIICase() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: tableExistsTxSchema())
        for name in ["_storagekit_meta", "_STORAGEKIT_meta"] {
            let error = await thrownStorageError { _ = try await storage.tableExists(name) }
            #expect(error == StorageError.invalidQuery(detail: "reserved table name: \(name)"), "name \(name)")
        }
        await storage.close()
    }

    @Test func closedConnectionThrowsBackendErrorNotFalse() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: tableExistsTxSchema())
        await storage.close()
        let error = await thrownStorageError { _ = try await storage.tableExists("t") }
        switch error {
        case .backendError?:
            break
        default:
            Issue.record("tableExists after close: expected backendError, got \(String(describing: error))")
        }
    }

}

@Suite(.persistenceScratchDirectory)
struct TableExistsWrapperTests {

    @Test func faultingStorageForwardsTableExists() async throws {
        let inner = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await inner.open(schema: tableExistsTxSchema())
        let wrapped = FaultingStorage(wrapping: inner, cell: FaultCell(table: "none"))
        let present = try await wrapped.tableExists("t")
        let absent = try await wrapped.tableExists("nope")
        #expect(present)
        #expect(!absent)
        await inner.close()
    }

    @Test func blockHandleOnlyStorageForwardsTableExists() async throws {
        let inner = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await inner.open(schema: tableExistsTxSchema())
        let wrapped = BlockHandleOnlyStorage(wrapping: inner)
        let present = try await wrapped.tableExists("t")
        let absent = try await wrapped.tableExists("nope")
        #expect(present)
        #expect(!absent)
        await inner.close()
    }

    @Test(arguments: AuditForwardingWrapper.allCases)
    func auditTableExistsIsForwardedByTestWrappers(_ wrapper: AuditForwardingWrapper) async throws {
        let inner = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await inner.auditLog.append(AuditEvent(
            eventID: UUID(), estateUuid: UUID(), rowId: UUID(),
            hlc: HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 1), verb: "capture",
            beforeBitmaps: nil, afterBitmaps: (1, 2, 4),
            beforeLatticeAnchor: nil, afterLatticeAnchor: LatticeAnchor(udcCode: 0), actor: "test"))
        #expect(try await wrapper.wrap(inner).auditTableExists())
    }
}
