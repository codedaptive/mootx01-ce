import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

@Suite("PostgreSQL text ordering under ICU")
struct PostgreSQLTextOrderBytesTests {
    private static let schema = SchemaDeclaration(
        kitID: "PostgreSQLTextOrderBytesTests", version: 1,
        tables: [
            TableDeclaration(name: "labels", columns: [
                .text("id"), .text("label"), .int("rank")
            ], primaryKey: ["id"]),
            TableDeclaration(name: "typed_values", columns: [
                .text("id"), .int("int_value"), .float("float_value"), .bool("bool_value"),
                .uuid("uuid_value"), .timestamp("timestamp_value"), .blob("blob_value"),
                .json("json_value")
            ], primaryKey: ["id"])
        ])

    private func withICUStorage(
        schema: SchemaDeclaration = Self.schema,
        encryption: EstateEncryptionConfig = .plaintext,
        _ body: (PostgreSQLStorage, String) async throws -> Void
    ) async throws {
        let base = try PostgreSQLTestDatabase.requireBaseURL()
        let name = "moot_test_\(getpid())_" + String(format: "%016llx", UInt64.random(in: .min ... .max))
        let url = try PostgreSQLTestDatabase.replacingDatabase(in: base, with: name)
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 1),
            encryptionConfig: encryption, cacheConfig: .disabled))
        do {
            // The lane cluster uses initdb --no-locale, and macOS libc UTF-8
            // collation is near code-point order; ICU gives a discriminating locale.
            try await PostgreSQLTestDatabase.withStatements(in: base) { execute in
                _ = try await execute("CREATE DATABASE \"\(name)\" TEMPLATE template0 ENCODING 'UTF8' LOCALE_PROVIDER icu ICU_LOCALE 'en-US' LOCALE 'C'")
            }
            try await storage.open(schema: schema)
            try await body(storage, url)
        } catch {
            await storage.close()
            await PostgreSQLTestDatabase.drop(name: name, base: base)
            throw error
        }
        await storage.close()
        await PostgreSQLTestDatabase.drop(name: name, base: base)
    }

    // slow: live PostgreSQL test creates and drops an ICU database.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage))
    func liveTextOrderByIsByteOrderUnderAnICULocale() async throws {
        try await withICUStorage { storage, url in
            let localeOrder = try await PostgreSQLTestDatabase.strings(
                "SELECT string_agg(x, ',' ORDER BY x) FROM (VALUES ('B'),('a'),('z'),('é')) t(x)", in: url)
            try #require(localeOrder == ["a,B,é,z"])
            for (rank, label) in ["B", "a", "z", "é"].enumerated() {
                try await storage.rowStore.insert(table: "labels", values: [
                    "id": .text(label), "label": .text(label), "rank": .int(Int64(rank))
                ])
            }
            for (direction, expected) in [
                (OrderDirection.ascending, ["B", "a", "z", "é"]),
                (OrderDirection.descending, ["é", "z", "a", "B"])
            ] {
                let order = [OrderClause(column: Column(table: "labels", name: "label"), direction: direction)]
                let expectedValues = expected.map { TypedValue.text($0) }
                let full = try await storage.rowStore.query(
                    table: "labels", where: nil, orderBy: order, limit: nil, offset: nil)
                #expect(full.map { $0["label"] } == expectedValues, "full query \(direction)")
                let omitted = try await storage.rowStore.query(
                    table: "labels", where: nil, orderBy: order, limit: nil, offset: nil, columns: ["id"])
                #expect(omitted.map { $0["id"] } == expectedValues, "unselected label \(direction)")
                #expect(omitted.allSatisfy { Set($0.values.keys) == ["id"] })
                let included = try await storage.rowStore.query(
                    table: "labels", where: nil, orderBy: order, limit: nil, offset: nil, columns: ["id", "label"])
                #expect(included.map { $0["label"] } == expectedValues, "selected label \(direction)")
                let lenient = try await storage.rowStore.querySkipCorrupt(
                    table: "labels", where: nil, orderBy: order, limit: nil, offset: nil, columns: nil)
                #expect(lenient.skipped == 0)
                #expect(lenient.rows.map { $0["label"] } == expectedValues, "lenient query \(direction)")
                let transactionRows = try await storage.transaction(isolation: .readCommitted) { txn in
                    try await txn.rowStore.query(table: "labels", where: nil, orderBy: order, limit: nil, offset: nil)
                }
                #expect(transactionRows.map { $0["label"] } == expectedValues, "transaction query \(direction)")
            }
        }
    }

    // slow: live PostgreSQL test creates and drops an ICU database.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage))
    func liveGeneratedTextOrderByIsByteOrderUnderAnICULocale() async throws {
        let schema = SchemaDeclaration(kitID: "GeneratedTextOrder", version: 1, tables: [
            TableDeclaration(name: "labels", columns: [.text("id"), .text("label")], primaryKey: ["id"],
                generatedColumns: [GeneratedColumn(name: "generated_label", type: .text, expression: .column("label"))])
        ])
        try await withICUStorage(schema: schema) { storage, _ in
            for label in ["B", "a", "z", "é"] {
                try await storage.rowStore.insert(table: "labels", values: ["id": .text(label), "label": .text(label)])
            }
            for (direction, expected) in [
                (OrderDirection.ascending, ["B", "a", "z", "é"]),
                (OrderDirection.descending, ["é", "z", "a", "B"])
            ] {
                let rows = try await storage.rowStore.query(
                    table: "labels", where: nil,
                    orderBy: [OrderClause(column: Column(table: "labels", name: "generated_label"), direction: direction)],
                    limit: nil, offset: nil)
                #expect(rows.map { $0["generated_label"] } == expected.map { .text($0) })
            }
        }
    }

    // slow: live PostgreSQL test creates and drops an ICU database.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage))
    func liveProtectedTextOrderByIsStoredValueOrderUnderAnICULocale() async throws {
        let schema = SchemaDeclaration(kitID: "ProtectedTextOrder", version: 1, tables: [
            TableDeclaration(name: "drawers", columns: [
                .text("id"), .text("content"), .text("subject", nullable: true),
                .text("ssc_facts", nullable: true), .text("keyID", nullable: true)
            ], primaryKey: ["id"])
        ])
        let encryption = EstateEncryptionConfig(.rowEncryption)
        let keyID = try #require(encryption.keyIdentifier).replacingOccurrences(of: "'", with: "''")
        try await withICUStorage(schema: schema, encryption: encryption) { storage, url in
            let localeOrder = try await PostgreSQLTestDatabase.strings(
                "SELECT string_agg(x, ',' ORDER BY x) FROM (VALUES ('B'),('a'),('z'),('é')) t(x)", in: url)
            try #require(localeOrder == ["a,B,é,z"])
            let table = "\"\(PostgreSQLStorage.estateSchemaName)\".\"drawers\""
            // content is a Mode 2 protected column. Seed via SQL to test ordering
            // the stored value whatever it holds; ordering has no protection branch.
            try await PostgreSQLTestDatabase.withStatements(in: url) { execute in
                for label in ["B", "a", "z", "é"] {
                    let literal = label.replacingOccurrences(of: "'", with: "''")
                    _ = try await execute("INSERT INTO \(table) (\"id\",\"content\",\"keyID\") VALUES ('\(literal)','\(literal)','\(keyID)')")
                }
            }
            for (direction, sqlDirection, expected) in [
                (OrderDirection.ascending, "ASC", ["B", "a", "z", "é"]),
                (OrderDirection.descending, "DESC", ["é", "z", "a", "B"])
            ] {
                let storedOrder = try await PostgreSQLTestDatabase.strings(
                    "SELECT \"id\" FROM \(table) ORDER BY \"content\" COLLATE \"C\" \(sqlDirection)", in: url)
                let rows = try await storage.rowStore.query(
                    table: "drawers", where: nil,
                    orderBy: [OrderClause(column: Column(table: "drawers", name: "content"), direction: direction)],
                    limit: nil, offset: nil, columns: ["id"])
                #expect(rows.map { $0["id"] } == expected.map { .text($0) })
                #expect(rows.map { $0["id"] } == storedOrder.map { .text($0) })
                #expect(rows.allSatisfy { Set($0.values.keys) == ["id"] })
            }
        }
    }

    // slow: live PostgreSQL test creates and drops an ICU database.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage))
    func liveUndeclaredTextColumnOrderByKeepsTheDatabaseCollation() async throws {
        try await withICUStorage { storage, url in
            let table = "\"\(PostgreSQLStorage.estateSchemaName)\".\"labels\""
            try await PostgreSQLTestDatabase.withStatements(in: url) { execute in
                _ = try await execute("ALTER TABLE \(table) ADD COLUMN \"extra\" TEXT")
                _ = try await execute("INSERT INTO \(table) (\"id\", \"label\", \"rank\", \"extra\") VALUES ('B','B',0,'B'),('a','a',1,'a'),('z','z',2,'z'),('é','é',3,'é')")
            }
            let rows = try await storage.rowStore.query(
                table: "labels", where: nil,
                orderBy: [OrderClause(column: Column(table: "labels", name: "extra"), direction: .ascending)],
                limit: nil, offset: nil)
            #expect(rows.map { $0["id"] } == [.text("a"), .text("B"), .text("é"), .text("z")])
        }
    }

    // slow: live PostgreSQL test creates and drops an ICU database.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage))
    func liveUndeclaredTableOrderByRunsUnderAnICULocale() async throws {
        try await withICUStorage { storage, url in
            let table = "\"\(PostgreSQLStorage.estateSchemaName)\".\"undeclared_order\""
            try await PostgreSQLTestDatabase.withStatements(in: url) { execute in
                _ = try await execute("CREATE TABLE \(table) (\"rank\" INTEGER, \"label\" TEXT)")
                _ = try await execute("INSERT INTO \(table) VALUES (2,'B'),(1,'a'),(3,'é')")
            }
            for column in ["rank", "label"] {
                let rows = try await storage.rowStore.query(
                    table: "undeclared_order", where: nil,
                    orderBy: [OrderClause(column: Column(table: "undeclared_order", name: column), direction: .ascending)],
                    limit: nil, offset: nil)
                #expect(rows.count == 3)
                #expect(rows.allSatisfy { $0.values.isEmpty })
            }
        }
    }

    // slow: live PostgreSQL test creates and drops an ICU database.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage))
    func liveNonTextOrderByRunsUnderAnICULocale() async throws {
        try await withICUStorage { storage, _ in
            let lowUUID = try #require(UUID(uuidString: "00000000-0000-0000-0000-000000000001"))
            let highUUID = try #require(UUID(uuidString: "00000000-0000-0000-0000-000000000002"))
            try await storage.rowStore.insert(table: "typed_values", values: [
                "id": .text("high"), "int_value": .int(2), "float_value": .float(2.5),
                "bool_value": .bool(true), "uuid_value": .uuid(highUUID),
                "timestamp_value": .timestamp(Date(timeIntervalSince1970: 2)),
                "blob_value": .blob(Data([2])), "json_value": .json(Data("2".utf8))
            ])
            try await storage.rowStore.insert(table: "typed_values", values: [
                "id": .text("low"), "int_value": .int(1), "float_value": .float(1.5),
                "bool_value": .bool(false), "uuid_value": .uuid(lowUUID),
                "timestamp_value": .timestamp(Date(timeIntervalSince1970: 1)),
                "blob_value": .blob(Data([1])), "json_value": .json(Data("1".utf8))
            ])
            for column in ["int_value", "float_value", "bool_value", "uuid_value", "timestamp_value", "blob_value", "json_value"] {
                let order = [OrderClause(column: Column(table: "typed_values", name: column), direction: .ascending)]
                let rows = try await storage.rowStore.query(
                    table: "typed_values", where: nil, orderBy: order, limit: nil, offset: nil)
                #expect(rows.map { $0["id"] } == [.text("low"), .text("high")], "ordering \(column)")
            }
        }
    }
}
