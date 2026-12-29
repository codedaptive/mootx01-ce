import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

/// Schema declaration + real ICU PostgreSQL catalog + RowStore. Plans are read
/// from the SQL PostgreSQL observed the RowStore execute, not a copied emitter.
@Suite("Index collation joins the live PostgreSQL planner and RowStore")
struct PostgreSQLIndexCollationIntegrationTests {
    private let collatedDefinition = "CREATE INDEX idx_items ON moot.items USING btree (k COLLATE \"C\", n, g COLLATE \"C\")"
    private let uncollatedDefinition = "CREATE INDEX idx_items ON moot.items USING btree (k, n, g)"

    private func schema(collated: Bool) -> SchemaDeclaration {
        SchemaDeclaration(kitID: "LiveIndexCollation", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.text("k"), .int("n")], primaryKey: [],
                generatedColumns: [GeneratedColumn(name: "g", type: .text, expression: .column("k"))])
        ], indices: [IndexDeclaration(name: "idx_items", table: "items", columns: ["k", "n", "g"],
                                     collation: collated ? .byteOrder : nil)])
    }

    private func storage(url: String, estateID: UUID) -> PostgreSQLStorage {
        PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: estateID, backend: .postgresql(connectionString: url, poolSize: 1),
            encryptionConfig: .plaintext, cacheConfig: .disabled))
    }

    private func withICUStorage(
        collated: Bool,
        _ body: (PostgreSQLStorage, String, UUID) async throws -> Void
    ) async throws {
        let base = try PostgreSQLTestDatabase.requireBaseURL()
        let name = "moot_test_\(getpid())_" + UUID().uuidString.replacingOccurrences(of: "-", with: "").lowercased()
        let url = try PostgreSQLTestDatabase.replacingDatabase(in: base, with: name)
        let estateID = UUID()
        let subject = storage(url: url, estateID: estateID)
        // Only this newly created database is changed or dropped by this fixture.
        try await PostgreSQLTestDatabase.withStatements(in: base) { execute in
            _ = try await execute("CREATE DATABASE \"\(name)\" TEMPLATE template0 ENCODING 'UTF8' LOCALE_PROVIDER icu ICU_LOCALE 'en-US' LOCALE 'C'")
        }
        do {
            let localeOrder = try await PostgreSQLTestDatabase.strings(
                "SELECT string_agg(x, ',' ORDER BY x) FROM (VALUES ('B'),('a'),('z'),('é')) t(x)", in: url)
            try #require(localeOrder == ["a,B,é,z"], "fixture must distinguish ICU from byte ordering")
            try await subject.open(schema: schema(collated: collated))
            try await body(subject, url, estateID)
        } catch {
            await subject.close()
            await PostgreSQLTestDatabase.drop(name: name, base: base)
            throw error
        }
        await subject.close()
        await PostgreSQLTestDatabase.drop(name: name, base: base)
    }

    private func indexDefinition(in url: String) async throws -> String {
        let definitions = try await PostgreSQLTestDatabase.strings(
            "SELECT indexdef FROM pg_indexes WHERE schemaname = 'moot' AND tablename = 'items' AND indexname = 'idx_items'", in: url)
        try #require(definitions.count == 1)
        return try #require(definitions.first)
    }

    /// Each test owns its database. The completed RowStore query is the only
    /// other client SELECT from items; reading pg_stat_activity needs no sleep,
    /// sampling race or new production seam. PostgreSQL retains its placeholders.
    private func observedRowStoreSQL(in url: String) async throws -> String {
        let statements = try await PostgreSQLTestDatabase.strings("""
            SELECT query FROM pg_stat_activity
            WHERE datname = current_database() AND pid <> pg_backend_pid()
              AND left(query, 6) = 'SELECT' AND position('FROM "items"' in query) > 0
            ORDER BY query_start DESC LIMIT 1
            """, in: url)
        try #require(statements.count == 1, "the real RowStore SELECT must be observable")
        return try #require(statements.first)
    }

    private func expectIndexScan(_ plan: [String]) {
        #expect(plan.contains { $0.contains("Index Scan using idx_items") || $0.contains("Index Only Scan using idx_items") },
                "the declared byte-order index must serve the observed RowStore statement: \(plan)")
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage))
    func liveByteOrderIndexCollatesOnlyDeclaredTextKeys() async throws {
        try await withICUStorage(collated: true) { subject, url, _ in
            #expect(try await indexDefinition(in: url) == collatedDefinition)
            _ = try await subject.rowStore.insert(table: "items", values: ["k": .text("é"), "n": .int(7)])
            let rows = try await subject.rowStore.query(table: "items", where: nil, orderBy: [], limit: nil, offset: nil)
            #expect(rows.count == 1)
            #expect(rows.first?["k"] == .text("é"))
            #expect(rows.first?["n"] == .int(7))
            #expect(rows.first?["g"] == .text("é"))
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage))
    func liveRowStoreRangeAndOrderUseByteOrderIndex() async throws {
        try await withICUStorage(collated: true) { subject, url, _ in
            try await PostgreSQLTestDatabase.withStatements(in: url) { execute in
                _ = try await execute("INSERT INTO moot.items (k,n) SELECT 'key-' || lpad(i::text,5,'0'), i FROM generate_series(0,9999) i")
                _ = try await execute("ANALYZE moot.items")
            }
            let column = Column(table: "items", name: "k")
            let range: StoragePredicate = .and([.gte(column, .text("key-05000")), .lt(column, .text("key-05010"))])
            let rows = try await subject.rowStore.query(table: "items", where: range,
                orderBy: [OrderClause(column: column, direction: .ascending)], limit: nil, offset: nil)
            #expect(rows.map { $0["k"] } == ["key-05000", "key-05001", "key-05002", "key-05003", "key-05004",
                                           "key-05005", "key-05006", "key-05007", "key-05008", "key-05009"].map { .text($0) })
            let rangeSQL = try await observedRowStoreSQL(in: url)
            let rangePlan = try await PostgreSQLTestDatabase.withStatements(in: url) { execute in
                _ = try await execute("SET search_path TO moot, public")
                _ = try await execute("PREPARE inspected_range(text,text) AS \(rangeSQL)")
                return try await execute("EXPLAIN (COSTS OFF) EXECUTE inspected_range('key-05000','key-05010')")
            }
            expectIndexScan(rangePlan)

            let ordered = try await subject.rowStore.query(table: "items", where: nil,
                orderBy: [OrderClause(column: column, direction: .ascending)], limit: 10, offset: nil)
            #expect(ordered.map { $0["k"] } == ["key-00000", "key-00001", "key-00002", "key-00003", "key-00004",
                                              "key-00005", "key-00006", "key-00007", "key-00008", "key-00009"].map { .text($0) })
            let orderSQL = try await observedRowStoreSQL(in: url)
            let orderPlan = try await PostgreSQLTestDatabase.withStatements(in: url) { execute in
                _ = try await execute("SET search_path TO moot, public")
                return try await execute("EXPLAIN (COSTS OFF) \(orderSQL)")
            }
            expectIndexScan(orderPlan)
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage))
    func liveUncollatedIndexDefinitionIsUnchanged() async throws {
        try await withICUStorage(collated: false) { _, url, _ in
            let definition = try await indexDefinition(in: url)
            #expect(definition == uncollatedDefinition)
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage))
    func liveSameNameReopenDoesNotRewriteIndex() async throws {
        try await withICUStorage(collated: false) { subject, url, estateID in
            #expect(try await indexDefinition(in: url) == uncollatedDefinition)
            await subject.close()
            let reopened = storage(url: url, estateID: estateID)
            do {
                try await reopened.open(schema: schema(collated: true))
                #expect(try await indexDefinition(in: url) == uncollatedDefinition)
            } catch {
                await reopened.close()
                throw error
            }
            await reopened.close()
        }
    }
}
