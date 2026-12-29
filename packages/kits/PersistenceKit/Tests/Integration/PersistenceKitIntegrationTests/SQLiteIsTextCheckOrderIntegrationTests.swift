import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteIsTextCheckOrderIntegrationTests: WithIndicesDroppedFixture {

    @Test func sqliteRowReadsCheckTheProjectionBeforeIsText() async throws {
        let storage = try await storeWithGhostColumn()
        let predicate = StoragePredicate.isText(Column(table: "items", name: "nope"))
        let reads: [(String, () async throws -> Void)] = [
            ("query", {
                _ = try await storage.rowStore.query(
                    table: "items", where: predicate, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }),
            ("querySkipCorrupt", {
                _ = try await storage.rowStore.querySkipCorrupt(
                    table: "items", where: predicate, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }),
        ]
        for (name, read) in reads {
            await #expect(throws: Self.ghost, "\(name)") { try await read() }
        }
        await storage.close()
    }

    @Test func sqliteRowStoreRefusesIsTextOnATableWithNoDeclaration() async throws {
        let storage = try await storeWithUndeclaredTable()
        let predicate = StoragePredicate.isText(Column(table: "loose", name: "note"))
        let refusal = StorageError.undeclaredColumn(table: "loose", column: "note")
        let reads: [(String, () async throws -> Void)] = [
            ("query", { _ = try await storage.rowStore.query(table: "loose", where: predicate) }),
            ("count", { _ = try await storage.rowStore.count(table: "loose", where: predicate) }),
            ("querySkipCorrupt", {
                _ = try await storage.rowStore.querySkipCorrupt(
                    table: "loose", where: predicate, orderBy: [], limit: nil, offset: nil, columns: nil)
            }),
        ]
        for (name, read) in reads {
            await #expect(throws: refusal, "\(name)") { try await read() }
        }
        await storage.close()
    }

    @Test func sqliteDatasetIsTextReadsTheCatalogAfterTheProjectionCheck() async throws {
        let (storage, ds, id) = try await datasetWithRows()
        await #expect(throws: StorageError.undeclaredColumn(table: datasetTableName(id), column: "ghost")) {
            _ = try await ds.queryRows(
                id: id, predicate: .isText(Column(table: "", name: "nope")), orderBy: [], limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
        await storage.close()
    }
}
