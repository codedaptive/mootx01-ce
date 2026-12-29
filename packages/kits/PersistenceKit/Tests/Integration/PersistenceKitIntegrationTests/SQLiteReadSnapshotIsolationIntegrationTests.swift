import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite("SQLiteReadSnapshotIsolationIntegrationTests", .persistenceScratchDirectory)
struct SQLiteReadSnapshotIsolationIntegrationTests: WithIndicesDroppedFixture {
    @Test func readSnapshotKeepsItsViewWhileAnotherConnectionCommits() async throws {
        let (reader, url) = try Self.makeStorage()
        try await reader.open(schema: Self.schema)
        _ = try await reader.rowStore.insert(table: "items", values: ["id": .text("a"), "value": .text("first")])
        let writer = try SQLiteStorage(configuration: Self.configuration(url))
        try await writer.openExisting(schema: Self.schema)

        let counts = try await reader.readSnapshot { snapshot in
            let first = try await snapshot.rowStore.count(table: "items", where: nil)
            _ = try await writer.rowStore.insert(table: "items", values: ["id": .text("b"), "value": .text("second")])
            let second = try await snapshot.rowStore.count(table: "items", where: nil)
            return [first, second]
        }
        #expect(counts == [1, 1])
        #expect(try await reader.rowStore.count(table: "items", where: nil) == 2)
        await writer.close()
        await reader.close()
    }
}
