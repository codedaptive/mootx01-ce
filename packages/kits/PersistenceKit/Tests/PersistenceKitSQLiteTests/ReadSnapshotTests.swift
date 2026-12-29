import PersistenceKitSQLiteTestSupport
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite("ReadSnapshotTests", .persistenceScratchDirectory, .timeLimit(.minutes(1)))
struct ReadSnapshotTests {
    @Test(arguments: ["handleRow", "storageRow", "blob", "audit", "open", "migrate", "dataset"])
    func readSnapshotRefusesWrites(_ operation: String) async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("\(operation).sqlite"))
        try await storage.open(schema: markerSchema)
        _ = try await storage.rowStore.insert(table: "markers", values: ["id": .text("seed"), "racer": .text("committed")])
        let dataset = try #require(UUID(uuidString: "00000000-0000-0000-0000-000000000001"))
        let event = fixtureAuditEvent()
        let fresh = SchemaDeclaration(kitID: "fresh", version: 1, tables: [
            TableDeclaration(name: "fresh", columns: [.text("id")], primaryKey: ["id"]),
        ])
        let readCount = try await storage.readSnapshot { snapshot in
            let count = try await snapshot.rowStore.count(table: "markers", where: nil)
            let error = await thrownStorageError {
                switch operation {
                case "handleRow":
                    _ = try await snapshot.rowStore.insert(table: "markers", values: ["id": .text("refused"), "racer": .text("x")])
                case "storageRow":
                    _ = try await storage.rowStore.insert(table: "markers", values: ["id": .text("refused"), "racer": .text("x")])
                case "blob": try await snapshot.blobStore.put(key: "refused", bytes: Data([1]))
                case "audit": try await snapshot.auditLog.append(event)
                case "open": try await storage.open(schema: fresh)
                case "migrate": try await storage.migrate(to: fresh)
                default: try await storage.datasetStore.createDataset(id: dataset, schema: admissionOpenDatasetSchema, indexes: [])
                }
            }
            if case .backendError(let text) = error {
                #expect(text.hasSuffix(": refused inside a read snapshot"))
                if operation == "handleRow" || operation == "storageRow" {
                    #expect(text == "a write: refused inside a read snapshot")
                }
            } else {
                Issue.record("expected snapshot write refusal, got \(String(describing: error))")
            }
            return count
        }
        #expect(readCount == 1)
        #expect(try await storage.rowStore.count(table: "markers", where: nil) == 1)
        #expect(try await storage.blobStore.exists(key: "refused") == false)
        #expect(try await storage.auditLog.eventsForRow(event.rowId).isEmpty)
        #expect(try await storage.tableExists("fresh") == false)
        #expect(try await storage.tableExists("ds_00000000000000000000000000000001") == false)
        await storage.close()
    }

    @Test(arguments: ["transactionInSnapshot", "snapshotInTransaction", "snapshotInSnapshot"])
    func readSnapshotNestingConflicts(_ scenario: String) async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("\(scenario).sqlite"))
        try await storage.open(schema: markerSchema)
        let error: StorageError?
        if scenario == "snapshotInTransaction" {
            error = await thrownStorageError {
                try await storage.transaction { _ in try await storage.readSnapshot { _ in } }
            }
        } else {
            error = await thrownStorageError {
                try await storage.readSnapshot { _ in
                    if scenario == "transactionInSnapshot" {
                        try await storage.transaction { _ in }
                    } else {
                        try await storage.readSnapshot { _ in }
                    }
                }
            }
        }
        if case .transactionConflict = error {} else { Issue.record("expected transactionConflict, got \(String(describing: error))") }
        try await storage.transaction { transaction in
            _ = try await transaction.rowStore.insert(table: "markers", values: ["id": .text("after"), "racer": .text("ok")])
        }
        #expect(try await storage.rowStore.count(table: "markers", where: nil) == 1)
        await storage.close()
    }

    @Test func readSnapshotOnAdmittedStorage() async throws {
        let url = PersistenceScratchDirectory.url("admitted.sqlite")
        try rawFixture(at: url, legacyFixture)
        let before = try Data(contentsOf: url)
        let storage = try #require(try SQLiteStorage.admit(configuration: admissionOpenConfiguration(url)))
        let count = try await storage.readSnapshot { snapshot in
            try await snapshot.rowStore.count(table: "legacy", where: nil)
        }
        #expect(count == 1)
        await storage.close()
        #expect(try Data(contentsOf: url) == before)
    }

    @Test func readSnapshotPropagatesBlockError() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("error.sqlite"))
        try await storage.open(schema: markerSchema)
        await #expect(throws: InjectedFailure.self) {
            try await storage.readSnapshot { _ in throw InjectedFailure() }
        }
        _ = try await storage.rowStore.insert(table: "markers", values: ["id": .text("after"), "racer": .text("ok")])
        #expect(try await storage.rowStore.count(table: "markers", where: nil) == 1)
        await storage.close()
    }

    @Test func readSnapshotAllowsOpenExisting() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("existing.sqlite"))
        try await storage.open(schema: markerSchema)
        _ = try await storage.rowStore.insert(table: "markers", values: ["id": .text("seed"), "racer": .text("ok")])
        let count = try await storage.readSnapshot { snapshot in
            try await storage.openExisting(schema: markerSchema)
            return try await snapshot.rowStore.count(table: "markers", where: nil)
        }
        #expect(count == 1)
        await storage.close()
    }

    @Test func foreignWriteWaitsForReadSnapshot() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("gate.sqlite"))
        try await storage.open(schema: markerSchema)
        let start = Signal(), completed = Signal()
        let writer = Task {
            await start.wait()
            _ = try await storage.rowStore.insert(table: "markers", values: ["id": .text("foreign"), "racer": .text("after")])
            await completed.fire()
        }
        let count = try await storage.readSnapshot { snapshot in
            await start.fire()
            await ForeignWriteGateTests().awaitWaitingWrites(storage, .sqlite, 1)
            #expect(await completed.isFired == false)
            return try await snapshot.rowStore.count(table: "markers", where: nil)
        }
        #expect(count == 0)
        try await writer.value
        #expect(try await storage.rowStore.count(table: "markers", where: nil) == 1)
        await storage.close()
    }
}
