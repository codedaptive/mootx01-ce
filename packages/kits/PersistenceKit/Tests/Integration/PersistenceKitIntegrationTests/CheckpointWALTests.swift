import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct CheckpointWALTests: WithIndicesDroppedFixture {
    @Test func testCheckpointWALModesReportTheWAL() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        for id in ["one", "two", "three"] {
            _ = try await storage.rowStore.insert(table: "items", values: ["id": .text(id), "value": .text(id)])
        }
        let passive = try await storage.checkpointWAL(mode: .passive)
        #expect(passive.busy == false)
        #expect(passive.log > 0)
        #expect(passive.checkpointed == passive.log)

        _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("four"), "value": .text("four")])
        let truncate = try await storage.checkpointWAL(mode: .truncate)
        #expect(truncate.busy == false)
        #expect(truncate.log == 0)
        #expect(truncate.checkpointed == 0)
        let attributes = try FileManager.default.attributesOfItem(atPath: url.path + "-wal")
        #expect((attributes[.size] as? NSNumber)?.intValue == 0)
        await storage.close()
    }

    @Test(arguments: [WalCheckpointMode.passive, .truncate])
    func testCheckpointWALRefusesAdmittedNotActivated(mode: WalCheckpointMode) async throws {
        let (original, url) = try Self.makeStorage()
        try await original.open(schema: Self.schema)
        await original.close()
        let admitted = try #require(try SQLiteStorage.admit(configuration: Self.configuration(url)))
        do {
            _ = try await admitted.checkpointWAL(mode: mode)
            Issue.record("checkpointWAL must refuse before activation")
        } catch StorageError.backendError(let underlying) {
            #expect(underlying == "admitted storage is not activated; call activate() before checkpointWAL")
        } catch {
            Issue.record("expected backendError, got \(error)")
        }
        await admitted.close()
    }

    @Test func testCheckpointWALInsideDeferredBracketKeepsThreshold() async throws {
        let (storage, _) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        try await storage.withDeferredCheckpoints(walPages: 5_000) {
            _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("one"), "value": .text("one")])
            let result = try await storage.checkpointWAL(mode: .passive)
            #expect(result.busy == false)
            #expect(result.log > 0)
            #expect(result.checkpointed == result.log)
            #expect(try await storage.backend.pragmaInt64("wal_autocheckpoint") == 5_000)
        }
        #expect(try await storage.backend.pragmaInt64("wal_autocheckpoint") == 1_000)
        await storage.close()
    }

    @Test func testCheckpointWALInsideBulkBracketKeepsThreshold() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        try await storage.withDeferredCheckpoints(walPages: 5_000) {
            try await storage.withBulkWrites {
                _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("one"), "value": .text("one")])
                let result = try await storage.checkpointWAL(mode: .passive)
                #expect(result.busy == false)
                #expect(result.log > 0)
                #expect(result.checkpointed == result.log)
                #expect(try await storage.backend.pragmaInt64("wal_autocheckpoint") == 5_000)
                _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("two"), "value": .text("two")])
            }
            #expect(try await storage.backend.pragmaInt64("wal_autocheckpoint") == 5_000)
            let attributes = try FileManager.default.attributesOfItem(atPath: url.path + "-wal")
            #expect((attributes[.size] as? NSNumber)?.intValue == 0)
        }
        #expect(try await storage.backend.pragmaInt64("wal_autocheckpoint") == 1_000)
        await storage.close()
    }

    @Test(arguments: [WalCheckpointMode.passive, .truncate])
    func testCheckpointWALInsideTransactionIsRefused(mode: WalCheckpointMode) async throws {
        let (storage, _) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        try await storage.transaction(isolation: .serializable) { txn in
            do {
                _ = try await storage.checkpointWAL(mode: mode)
                Issue.record("checkpointWAL must refuse inside a transaction")
            } catch StorageError.backendError(let underlying) {
                #expect(underlying == "checkpointWAL: a transaction is open on this storage")
            } catch {
                Issue.record("expected backendError, got \(error)")
            }
            _ = try await txn.rowStore.insert(table: "items", values: ["id": .text("committed"), "value": .text("yes")])
        }
        let rows = try await storage.rowStore.query(table: "items", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == 1)
        #expect(rows.first?["value"] == .text("yes"))
        await storage.close()
    }

    @Test(arguments: [WalCheckpointMode.passive, .truncate])
    func testCheckpointWALFromAnotherTaskInsideReadSnapshotIsRefused(mode: WalCheckpointMode) async throws {
        let (storage, _) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        let (opened, openedSignal) = AsyncStream<Void>.makeStream()
        let (release, releaseSignal) = AsyncStream<Void>.makeStream()
        let snapshot = Task {
            try await storage.readSnapshot { _ in
                openedSignal.finish()
                for await _ in release {}
            }
        }
        for await _ in opened {}
        do {
            _ = try await storage.checkpointWAL(mode: mode)
            Issue.record("checkpointWAL must refuse while another task holds a read snapshot")
        } catch StorageError.backendError(let underlying) {
            #expect(underlying.contains("a transaction is open on this storage"))
        } catch {
            Issue.record("expected backendError, got \(error)")
        }
        releaseSignal.finish()
        try await snapshot.value
        await storage.close()
    }

    @Test func testCheckpointWALPassiveFromSecondStorageDoesNotBlockWriter() async throws {
        let (writer, url) = try Self.makeStorage()
        try await writer.open(schema: Self.schema)
        let checkpointer = try SQLiteStorage(configuration: Self.configuration(url))
        _ = try await writer.rowStore.insert(
            table: "items", values: ["id": .text("committed-before"), "value": .text("before")])
        try await writer.transaction(isolation: .serializable) { txn in
            _ = try await txn.rowStore.insert(table: "items", values: ["id": .text("committed"), "value": .text("yes")])
            let result = try await checkpointer.checkpointWAL(mode: .passive)
            #expect(result.log > 0)
            #expect(result.checkpointed == result.log)
        }
        let rows = try await writer.rowStore.query(table: "items", where: nil, orderBy: [], limit: nil, offset: nil)
        let values = Dictionary(uniqueKeysWithValues: rows.compactMap { row -> (String, TypedValue?)? in
            guard case .text(let id)? = row["id"] else { return nil }
            return (id, row["value"])
        })
        #expect(rows.count == 2)
        #expect(values == ["committed-before": .text("before"), "committed": .text("yes")])
        await checkpointer.close()
        await writer.close()
    }
}
