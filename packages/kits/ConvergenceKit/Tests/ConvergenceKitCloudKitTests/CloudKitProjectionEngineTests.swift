import Foundation
import Testing
import ConvergenceKit
import ConvergenceKitCloudKitTestSupport
import PersistenceKit
import PersistenceKitInMemory

@Suite struct CloudKitProjectionEngineTests {
    private static func manifest(excluded: Set<String>) -> SyncManifest {
        SyncManifest(kitID: "ProjectionKit", schemaVersion: 1, zoneIdentifier: "projection-zone", tables: [
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC,
                        excludedColumns: excluded)
        ])
    }

    private static func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "ProjectionKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [
                .uuid("id"),
                ColumnDeclaration(name: "title", type: .text, nullable: true),
                ColumnDeclaration(name: "score", type: .int, nullable: true)
            ], primaryKey: ["id"])
        ]))
        return storage
    }

    private static func fixture(senderExcludesScore: Bool = true) async throws -> TwoEstateFixture {
        let fixture = TwoEstateFixture(
            storageA: try await makeStorage(), storageB: try await makeStorage(), cloud: CloudZoneFake(),
            manifestA: manifest(excluded: senderExcludesScore ? ["score"] : []),
            manifestB: manifest(excluded: ["score"])
        )
        try await fixture.setUp()
        await fixture.detachAutomaticPush()
        return fixture
    }

    /// An excluded-only update is processed without an outbox entry.
    @Test func excludedOnlyUpdateIsNotEnqueued() async throws {
        let fixture = try await Self.fixture()
        let id = UUID()
        try await fixture.writeA(row: ["id": .uuid(id), "title": .text("original"), "score": .int(1)])
        #expect(try await fixture.engineA.push().pushed == 1)
        #expect(try await OutboxStore.readBatch(from: fixture.storageA).isEmpty)
        _ = try await fixture.storageA.rowStore.update(
            table: "items", values: ["score": .int(2)],
            where: .eq(Column(table: "items", name: "id"), .uuid(id))
        )
        // CloudKitStateActor+Enable.swift:293-300 awaits each change serially in one task per table.
        let sentinel = UUID()
        try await fixture.writeA(row: ["id": .uuid(sentinel), "title": .text("witness")])
        let entries = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(entries.count == 1)
        #expect(entries.first.flatMap { UUID(uuidString: $0.rowKey) } == sentinel)
        try await fixture.engineA.disable()
        try await fixture.engineB.disable()
    }

    /// A mixed update is queued with the synced value but without the excluded value.
    @Test func mixedUpdateQueuesProjectedValues() async throws {
        let fixture = try await Self.fixture()
        let id = UUID()
        try await fixture.writeA(row: ["id": .uuid(id), "title": .text("before"), "score": .int(1)])
        #expect(try await fixture.engineA.push().pushed == 1)
        try await fixture.writeA(row: ["id": .uuid(id), "title": .text("after"), "score": .int(2)])
        let entries = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(entries.count == 1)
        let entry = try #require(entries.first)
        #expect(UUID(uuidString: entry.rowKey) == id)
        let data = try #require(entry.valuesData)
        let values = try JSONDecoder().decode(SyncValueMap.self, from: data).asTypedValues
        #expect(values["title"] == .text("after"))
        #expect(values["score"] == nil)
        try await fixture.engineA.disable()
        try await fixture.engineB.disable()
    }

    /// An inbound record carrying a locally excluded value applies only its synced value.
    @Test func inboundExcludedValueIsDropped() async throws {
        let fixture = try await Self.fixture(senderExcludesScore: false)
        let id = UUID()
        try await fixture.writeA(row: ["id": .uuid(id), "title": .text("remote"), "score": .int(99)])
        let entry = try #require(try await OutboxStore.readBatch(from: fixture.storageA).first)
        let data = try #require(entry.valuesData)
        #expect(try JSONDecoder().decode(SyncValueMap.self, from: data).asTypedValues["score"] == .int(99))
        #expect(try await fixture.engineA.push().pushed == 1)
        #expect(try await fixture.engineB.pull().pulled == 1)
        let row = try #require(try await fixture.queryB(id: id))
        #expect(row["title"] == .text("remote"))
        #expect(row["score"] == nil || row["score"] == .null)
        try await fixture.engineA.disable()
        try await fixture.engineB.disable()
    }
}
