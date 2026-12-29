// InListChunkingTests.swift
//
// The bounded IN-list helpers against a real SQLite file. The in-memory
// backend has no bound-variable ceiling, so only SQLite shows the failure
// the helpers exist to prevent: a statement with more than 32,766 bound
// variables is refused with "too many SQL variables".

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("InListChunking", .persistenceScratchDirectory)
struct InListChunkingTests {
    // One value beyond SQLite's 32,766-variable ceiling.
    static let rows = 32_767

    private static let schema = SchemaDeclaration(
        kitID: "InListKit", version: 1,
        tables: [TableDeclaration(
            name: "items", columns: [.text("key"), .text("state")], primaryKey: ["key"])])

    /// One seed pass, captured at the one size the seeded cases need. The task owns
    /// its directory rather than borrowing any one case's scratch lifetime.
    private static let templates = Task<[Int: Data], Error> {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("pk-in-list-template-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("template.sqlite")
        var images: [Int: Data] = [:]
        var previous = 0
        for count in [rows] {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
            do {
                try await storage.migrate(to: schema)
                let lower = previous
                // These cases measure bounded IN helpers, not row insertion.
                // One fixture statement avoids an actor hop and row-key work per seed.
                try await storage.backend.gatedWrite { backend in
                    try backend.connection.exec("""
                        WITH RECURSIVE fixture(i) AS (
                            VALUES (\(lower))
                            UNION ALL SELECT i + 1 FROM fixture WHERE i + 1 < \(count)
                        )
                        INSERT INTO items (key, state) SELECT 'k' || i, 'new' FROM fixture
                        """)
                }
            } catch {
                await storage.close()
                throw error
            }
            // Close checkpoints the WAL before the standalone file is copied.
            await storage.close()
            images[count] = try Data(contentsOf: url)
            previous = count
        }
        return images
    }

    func seededStorage(count: Int = Self.rows) async throws -> SQLiteStorage {
        let url = PersistenceScratchDirectory.url("t.sqlite")
        if count != 0 {
            let templates = try await Self.templates.value
            try #require(templates[count]).write(to: url)
        }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await storage.migrate(to: Self.schema)
        return storage
    }

    func keyValues(_ count: Int) -> [TypedValue] { (0..<count).map { .text("k\($0)") } }
    let keyColumn = Column(table: "items", name: "key")

    @Test("chunks are bounded and cover every value")
    func chunksAreBounded() {
        let sizes = InList.chunks(Array(0..<(2 * InList.chunkSize + 1))).map(\.count)
        #expect(sizes == [InList.chunkSize, InList.chunkSize, 1])
        #expect(InList.chunks([Int]()).isEmpty)
    }

    @Test("one unbounded IN list is refused by SQLite")
    func unboundedListIsRefused() async throws {
        let storage = try await seededStorage(count: 0)
        do {
            _ = try await storage.rowStore.query(
                table: "items", where: .in(keyColumn, keyValues(40_000)),
                orderBy: [], limit: nil, offset: nil)
            Issue.record("40,000 bound variables must be refused")
        } catch {
            #expect("\(error)".contains("too many SQL variables"))
        }
        await storage.close()
    }

    @Test("queryIn returns every row past the variable ceiling")
    func queryInReturnsEveryRow() async throws {
        let storage = try await seededStorage()
        for count in [0, 1, InList.chunkSize, 2_000, Self.rows] {
            let found = try await storage.rowStore.queryIn(
                table: "items", column: keyColumn, values: keyValues(count))
            let keys = Set(found.compactMap { row -> String? in
                if case .text(let k)? = row["key"] { return k }
                return nil
            })
            #expect(found.count == count)
            #expect(keys.count == count)
        }
        await storage.close()
    }

    @Test("queryIn applies the extra predicate to every chunk")
    func queryInAppliesExtra() async throws {
        // 32,766 keys plus the predicate's one bound value make 32,767 variables,
        // the fewest that exceed SQLite's 32,766-variable ceiling in one statement.
        // An empty result also checks that the predicate filters every chunk.
        let count = Self.rows - 1
        let storage = try await seededStorage()
        let found = try await storage.rowStore.queryIn(
            table: "items", column: keyColumn, values: keyValues(count),
            extra: .eq(Column(table: "items", name: "state"), .text("never")))
        #expect(found.isEmpty)
        await storage.close()
    }

    // slow: 32,767 rows are the minimum above SQLite's 32,766-variable ceiling; both mutations must reach every row.
    @Test("updateIn and deleteIn reach every chunk")
    func updateAndDeleteReachEveryChunk() async throws {
        let storage = try await seededStorage()
        let updated = try await storage.rowStore.updateIn(
            table: "items", set: ["state": .text("done")], column: keyColumn,
            values: keyValues(Self.rows))
        #expect(updated == Self.rows)
        let done = try await storage.rowStore.count(
            table: "items", where: .eq(Column(table: "items", name: "state"), .text("done")))
        #expect(done == Self.rows)
        let deleted = try await storage.rowStore.deleteIn(
            table: "items", column: keyColumn, values: keyValues(Self.rows))
        #expect(deleted == Self.rows)
        #expect(try await storage.rowStore.count(table: "items", where: nil) == 0)
        await storage.close()
    }
}
