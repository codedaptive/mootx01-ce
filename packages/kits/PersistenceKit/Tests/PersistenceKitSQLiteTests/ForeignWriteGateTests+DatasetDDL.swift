import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

extension ForeignWriteGateTests {


    @Test("a dataset batch from another task waits for an open transaction and survives its rollback",
          arguments: GateBackend.allCases)
    func foreignDatasetBatchWaitsAndSurvives(_ backend: GateBackend) async throws {
        let (storage, _) = try await makeStorage(backend)
        let datasets = try storage.datasetStore
        let datasetID = UUID()
        try await datasets.createDataset(id: datasetID,
            schema: DatasetSchema(columns: [.text("name")], primaryKeyColumn: "name"), indexes: [])
        let aID = UUID()
        let opened = Signal(), release = Signal(), batchDone = Signal()
        let a = heldTransaction(storage, aID: aID, opened: opened, release: release, fail: true)
        await opened.wait()
        let b = Task {
            try await datasets.appendRows(id: datasetID, rows: [["name": .text("b1")], ["name": .text("b2")]])
            await batchDone.fire()
        }
        await awaitWaitingWrites(storage, backend, 1)
        let finishedInsideA = await batchDone.isFired
        await release.fire()
        await #expect(throws: InjectedFailure.self) { try await a.value }
        try await b.value
        #expect(!finishedInsideA, "the dataset batch ran while A's transaction was open")
        #expect(try await val(storage, aID) == nil, "A rolled back: its row must be absent")
        let rows = try await datasets.queryRows(id: datasetID, predicate: nil, orderBy: [],
                                                limit: nil, offset: nil, columns: nil)
        #expect(rows.count == 2, "B's batch must survive A's rollback")
    }

    @Test("an owner's dataset batch inside its block commits and rolls back with the block",
          arguments: GateBackend.allCases)
    func ownerDatasetBatchJoinsBlock(_ backend: GateBackend) async throws {
        let (storage, _) = try await makeStorage(backend)
        let datasets = try storage.datasetStore
        let datasetID = UUID()
        try await datasets.createDataset(id: datasetID,
            schema: DatasetSchema(columns: [.text("name")], primaryKeyColumn: "name"), indexes: [])
        await #expect(throws: InjectedFailure.self) {
            try await storage.transaction(isolation: .serializable) { _ in
                try await datasets.appendRows(id: datasetID, rows: [["name": .text("rolled")]])
                throw InjectedFailure()
            }
        }
        try await storage.transaction(isolation: .serializable) { _ in
            try await datasets.appendRows(id: datasetID, rows: [["name": .text("kept")]])
        }
        let rows = try await datasets.queryRows(id: datasetID, predicate: nil, orderBy: [],
                                                limit: nil, offset: nil, columns: nil)
        #expect(rows.map { $0["name"] } == [.text("kept")], "only the committed block's batch remains")
    }

    @Test("foreign schema and dataset DDL during a rolled-back transaction waits and survives",
          arguments: GateBackend.allCases)
    func foreignDDLWaitsAndSurvives(_ backend: GateBackend) async throws {
        let (storage, _) = try await makeStorage(backend)
        let datasets = try storage.datasetStore
        let datasetID = UUID()
        let second = SchemaDeclaration(kitID: "ForeignWriteGateDDL", version: 1,
            tables: [TableDeclaration(name: "ddl_items",
                columns: [.uuid("id"), .text("val", nullable: true)], primaryKey: ["id"])])
        let aID = UUID()
        let opened = Signal(), release = Signal(), ddlDone = Signal()
        let a = heldTransaction(storage, aID: aID, opened: opened, release: release, fail: true)
        await opened.wait()
        let b = Task {
            try await storage.migrate(to: second)
            try await datasets.createDataset(id: datasetID,
                schema: DatasetSchema(columns: [.text("name")], primaryKeyColumn: "name"), indexes: [])
            await ddlDone.fire()
        }
        await awaitWaitingWrites(storage, backend, 1)
        let finishedInsideA = await ddlDone.isFired
        await release.fire()
        await #expect(throws: InjectedFailure.self) { try await a.value }
        try await b.value
        #expect(!finishedInsideA, "foreign DDL completed while A's transaction was open: it joined it")
        #expect(try await storage.currentSchemaVersion(for: "ForeignWriteGateDDL") == 1,
                "the foreign migration must survive A's rollback")
        _ = try await storage.rowStore.insert(table: "ddl_items", values: ["id": .uuid(UUID()), "val": .text("x")])
        try await datasets.appendRows(id: datasetID, rows: [["name": .text("after")]])
    }

    @Test("each DDL entry point alone waits for an open transaction and survives its rollback",
          arguments: ddlCases)
    func eachDDLCallWaitsAlone(_ backend: GateBackend, _ call: DDLCall) async throws {
        let (storage, dir) = try await makeStorage(backend)
        let datasets = try storage.datasetStore
        let datasetID = UUID()
        let datasetSchema = DatasetSchema(columns: [.text("name")], primaryKeyColumn: "name")
        let kit = "ForeignWriteGateDDL-\(call.rawValue)"
        let second = SchemaDeclaration(kitID: kit, version: 1,
            tables: [TableDeclaration(name: "ddl_items",
                columns: [.uuid("id"), .text("val", nullable: true)], primaryKey: ["id"])])
        switch call {
        case .renameSchemaKit: try await storage.migrate(to: second)
        case .dropDataset: try await datasets.createDataset(id: datasetID, schema: datasetSchema, indexes: [])
        case .open, .migrate, .createDataset, .mergeShard: break
        }
        let shardRowID = UUID()
        var shardURL: URL?
        if call == .mergeShard, let dir {
            let url = dir.appendingPathComponent("shard.sqlite")
            let shard = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
            try await shard.open(schema: Self.schema)
            _ = try await shard.rowStore.insert(table: "items", values: row(shardRowID, "shard"))
            await shard.close()
            shardURL = url
        }
        let opened = Signal(), release = Signal(), done = Signal()
        let aID = UUID()
        let a = heldTransaction(storage, aID: aID, opened: opened, release: release, fail: true)
        await opened.wait()
        let b = Task {
            switch call {
            case .open: try await storage.open(schema: second)
            case .migrate: try await storage.migrate(to: second)
            case .renameSchemaKit: _ = try await storage.renameSchemaKit(from: kit, to: kit + "-renamed")
            case .createDataset: try await datasets.createDataset(id: datasetID, schema: datasetSchema, indexes: [])
            case .dropDataset: try await datasets.dropDataset(id: datasetID)
            case .mergeShard:
                guard let sqlite = storage as? SQLiteStorage, let shardURL else { return }
                try await sqlite.mergeShard(url: shardURL, copySQL: [
                    "INSERT INTO items (id, val) SELECT id, val FROM shard.items"])
            }
            await done.fire()
        }
        await awaitWaitingWrites(storage, backend, 1)
        let finishedInsideA = await done.isFired
        await release.fire()
        await #expect(throws: InjectedFailure.self) { try await a.value }
        try await b.value
        #expect(!finishedInsideA, "\(call) completed while A's transaction was open: it joined it")
        #expect(try await val(storage, aID) == nil, "A rolled back: its row must be absent")
        switch call {
        case .open, .migrate:
            #expect(try await storage.currentSchemaVersion(for: kit) == 1, "\(call) must survive A's rollback")
        case .renameSchemaKit:
            #expect(try await storage.currentSchemaVersion(for: kit + "-renamed") == 1,
                    "the rename must survive A's rollback")
        case .createDataset:
            try await datasets.appendRows(id: datasetID, rows: [["name": .text("after")]])
        case .mergeShard:
            #expect(try await val(storage, shardRowID) == "shard", "the merged row must survive A's rollback")
        case .dropDataset:
            await #expect(throws: (any Error).self, "the drop must survive A's rollback") {
                _ = try await datasets.queryRows(id: datasetID, predicate: nil, orderBy: [],
                                                 limit: nil, offset: nil, columns: nil)
            }
        }
    }

    @Test("an owner's failing dataset batch inside a committing block leaves only the block's own row",
          arguments: GateBackend.allCases)
    func ownerFailingBatchInsideCommittingBracket(_ backend: GateBackend) async throws {
        let (storage, _) = try await makeStorage(backend)
        let datasets = try storage.datasetStore
        let datasetID = UUID()
        try await datasets.createDataset(id: datasetID,
            schema: DatasetSchema(columns: [.text("name")], primaryKeyColumn: "name"), indexes: [])
        let stream = storage.observer.observe(table: "items", events: [.insert])
        let batchStream = storage.observer.observe(table: datasetTableName(datasetID), events: [.insert])
        let outerID = UUID()
        try await storage.transaction(isolation: .serializable) { txn in
            _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(outerID), "val": .text("outer")])
            do {
                try await datasets.appendRows(id: datasetID, rows: [["name": .text("dup")], ["name": .text("dup")]])
                Issue.record("the duplicate-key batch must fail")
            } catch StorageError.duplicateKey {
            }
        }
        #expect(try await val(storage, outerID) == "outer", "the block's own row must commit")
        let rows = try await datasets.queryRows(id: datasetID, predicate: nil, orderBy: [],
                                                limit: nil, offset: nil, columns: nil)
        #expect(rows.isEmpty, "the failed batch's first row must be undone with it")
        let marker = UUID()
        _ = try await storage.rowStore.insert(table: "items", values: row(marker, "marker"))
        try await datasets.appendRows(id: datasetID, rows: [["name": .text("marker")]])
        let received = await beforeMarker(stream) { $0.rowKey == marker }
        let batchReceived = await beforeMarker(batchStream) { $0.values?["name"] == .text("marker") }
        #expect(received.compactMap(\.rowKey) == [outerID], "the block's row notifies once")
        #expect(batchReceived.isEmpty, "the undone batch row must not notify")
    }
}
