import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLite3
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteSpanDeletePlanIntegrationTests: WithIndicesDroppedFixture {
    private static let table = TableDeclaration(
        name: "vectors",
        columns: [
            .uuid("id"), .text("item_id", nullable: false), .int("vector_index", nullable: false),
            .text("model_id", nullable: false), .text("model_version", nullable: false),
            .int("kind", nullable: false), .int("dim", nullable: false), .blob("payload", nullable: false),
            .float("scale", nullable: true), .timestamp("filed_at", nullable: false), .json("ext", nullable: true),
            ColumnDeclaration(name: "generation", type: .int, nullable: false, defaultValue: .int(0)),
        ], primaryKey: ["id"],
        uniqueConstraints: [["item_id", "vector_index", "model_id", "generation"]])

    private static let indices = [
        IndexDeclaration(name: "idx_vectors_item", table: "vectors", columns: ["item_id"]),
        IndexDeclaration(name: "idx_vectors_model_item", table: "vectors", columns: ["model_id", "item_id"]),
        IndexDeclaration(name: "idx_vectors_filed_at_item", table: "vectors", columns: ["filed_at", "item_id"]),
        IndexDeclaration(name: "idx_vectors_model_generation", table: "vectors", columns: ["model_id", "generation"]),
    ]
    private static let spanIndex = IndexDeclaration(
        name: "idx_vectors_item_model_kind_generation", table: "vectors",
        columns: ["item_id", "model_id", "kind", "generation"])
    private static let lookup = """
        SELECT "id" FROM "vectors" WHERE ("item_id" = ? AND "model_id" = ? AND "kind" = ? AND "generation" = ?)
        """

    private static func schema(version: Int) -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "pk_span_delete_plan_swift", version: version, tables: [table],
            indices: version == 1 ? indices : indices + [spanIndex],
            migrations: version == 1 ? [] : [Migration(fromVersion: 1, toVersion: 2, operations: [.addIndex(spanIndex)])])
    }

    private static func plantStatistics(at url: URL, after: Bool) throws {
        var db: OpaquePointer?
        guard try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK else {
            throw StorageError.backendError(underlying: "statistics open failed")
        }
        defer { sqlite3_close(db) }
        guard sqlite3_exec(db, "ANALYZE", nil, nil, nil) == SQLITE_OK else {
            throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
        }
        var statement: OpaquePointer?
        guard sqlite3_prepare_v2(db, "SELECT count(*) FROM sqlite_stat1 WHERE tbl = 'vectors'", -1, &statement, nil) == SQLITE_OK else {
            throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
        }
        defer { sqlite3_finalize(statement) }
        guard sqlite3_step(statement) == SQLITE_ROW else {
            throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
        }
        try #require(sqlite3_column_int(statement, 0) == (after ? 7 : 6))
        var stats = [
            ("idx_vectors_item", "10000 1000"),
            ("idx_vectors_model_item", "10000 1000 1000"),
            ("idx_vectors_filed_at_item", "10000 1000 1000"),
            ("idx_vectors_model_generation", "10000 100 1"),
            ("sqlite_autoindex_vectors_1", "10000 1"),
            ("sqlite_autoindex_vectors_2", "10000 1000 1 1 1"),
        ]
        if after { stats.append(("idx_vectors_item_model_kind_generation", "10000 1000 1000 1000 1000")) }
        for (name, stat) in stats {
            let sql = "UPDATE sqlite_stat1 SET stat = '\(stat)' WHERE tbl = 'vectors' AND idx = '\(name)'"
            guard sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK else {
                throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
            }
            try #require(sqlite3_changes(db) == 1, "missing statistic for \(name)")
        }
    }

    private static func plan(at url: URL) throws -> [String] {
        var db: OpaquePointer?
        guard try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK else {
            throw StorageError.backendError(underlying: "plan open failed")
        }
        defer { sqlite3_close(db) }
        var statement: OpaquePointer?
        guard sqlite3_prepare_v2(db, "EXPLAIN QUERY PLAN \(lookup)", -1, &statement, nil) == SQLITE_OK else {
            throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
        }
        defer { sqlite3_finalize(statement) }
        var result: [String] = []
        var rc = sqlite3_step(statement)
        while rc == SQLITE_ROW {
            result.append(String(cString: sqlite3_column_text(statement, 3)))
            rc = sqlite3_step(statement)
        }
        guard rc == SQLITE_DONE else {
            throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
        }
        return result
    }

    @Test func spanDeleteLookupUsesFourColumnIndex() async throws {
        let (first, url) = try Self.makeStorage()
        try await first.open(schema: Self.schema(version: 1))
        try await first.transaction(isolation: .serializable) { transaction in
            for n in 0..<10_000 {
                _ = try await transaction.rowStore.insert(table: "vectors", values: [
                    "id": .uuid(UUID()), "item_id": .text("item-\(n % 100)"), "vector_index": .int(Int64(n)),
                    "model_id": .text("model-\(n % 5)"), "model_version": .text("1"),
                    "kind": .int(Int64(n % 4)), "dim": .int(1), "payload": .blob(Data([0])),
                    "filed_at": .timestamp(Date(timeIntervalSince1970: 0)), "generation": .int(Int64(n % 3)),
                ])
            }
        }
        await first.close()
        try Self.plantStatistics(at: url, after: false)
        let before = try Self.plan(at: url)
        print("PLAN before: \(before.joined(separator: "; "))")
        #expect(before.contains { $0.contains("idx_vectors_model_generation") })

        let upgraded = try SQLiteStorage(configuration: Self.configuration(url))
        try await migrateSchema(of: upgraded, to: Self.schema(version: 2), admission: mintSchemaUpgradeAdmission())
        await upgraded.close()
        try Self.plantStatistics(at: url, after: true)
        let after = try Self.plan(at: url)
        print("PLAN after: \(after.joined(separator: "; "))")
        #expect(after.contains { $0.contains("idx_vectors_item_model_kind_generation") })
    }
}
