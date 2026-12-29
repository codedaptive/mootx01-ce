// Integration: real SQLite storage delivers changes through the real storage observer.
import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes

@Suite struct CloudKitOutboundDisableRaceTests {
    @Test(arguments: [
        ("excluded only", ["score": TypedValue.int(43)], 0),
        ("mixed update", ["title": TypedValue.text("new"), "score": .int(43)], 1),
    ])
    func disable_waits_for_outbound_capture(
        testCase: (name: String, changes: [String: TypedValue], expectedCount: Int)
    ) async throws {
        let (name, changes, expectedCount) = testCase
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5),
            encryptionConfig: .plaintext))
        try await db.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.text("id"), .text("title"), .int("score")], primaryKey: ["id"])
        ]))
        let id = UUID().uuidString
        _ = try await db.rowStore.insert(table: "items", values: ["id": .text(id), "title": .text("old"), "score": .int(42)])
        let gate = OutboundGate()
        var manifest = SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "test", tables: [
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC,
                        excludedColumns: ["score"])
        ])
        manifest.outboundAuthorizer = gate
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(CloudZoneFake())
        try await engine.enable(manifest: manifest, storage: db)
        await engine.stateActor.detachDrainDebouncer()
        let observers = await engine.stateActor.observerTasks
        _ = try await db.rowStore.update(table: "items", values: changes,
            where: .eq(Column(table: "items", name: "id"), .text(id)))
        await gate.waitUntilReached()
        let disable = Task { try await engine.disable() }
        // disable() takes its turn of the lifecycle gate (free here), then clears isEnabled before
        // it awaits the observers; this loop polls isEnabled, so it yields until disable has begun.
        // With the debouncer detached, once isEnabled is false, disable()'s only suspension before
        // it clears the manifest is the observer await: the release lands during that await, or,
        // with no such await, after the manifest is cleared.
        while await engine.stateActor.isEnabled { await Task.yield() }
        await gate.release()
        try await disable.value
        let atReturn = try await OutboxStore.readBatch(from: db).filter { $0.rowKey == id }
        for observer in observers { await observer.value }
        let settled = try await OutboxStore.readBatch(from: db).filter { $0.rowKey == id }
        #expect(atReturn.count == expectedCount, "\(name): outbox at disable return")
        #expect(settled.count == expectedCount, "\(name): outbox after capture completes")
        #expect(atReturn.count == settled.count, "\(name): no append after disable returned")
        if let entry = settled.first {
            let values = try JSONDecoder().decode(SyncValueMap.self, from: #require(entry.valuesData)).asTypedValues
            #expect(values["score"] == nil, "\(name): excluded score is never exported")
        }
        await db.close()
    }
}
