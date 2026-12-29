import Foundation
import PersistenceKit
import Testing

extension ConformanceRunner {
    public func textPredicateFixtures() async throws {
        let columns: [ColumnDeclaration] = [
            .text("id"), .text("s", nullable: true), .int("n", nullable: true),
            .uuid("u", nullable: true), .timestamp("ts", nullable: true)
        ]
        let schema = SchemaDeclaration(kitID: "TextPredicate", version: 1, tables: [
            TableDeclaration(name: "cells", columns: columns, primaryKey: ["id"])
        ])
        let storage = try await factory()
        try await storage.open(schema: schema)
        defer { Task { await storage.close() } }
        var rows: [[String: TypedValue]] = [
            [
                "id": .text("text"), "s": .text("hello"),
                "u": .uuid(try #require(UUID(uuidString: "00000000-0000-0000-0000-000000000001"))),
                "ts": .timestamp(Date(timeIntervalSince1970: 1_700_000_000))
            ],
            ["id": .text("empty"), "s": .text(""), "u": .null, "ts": .null],
            ["id": .text("null"), "s": .null, "u": .null, "ts": .null],
            ["id": .text("absent")]
        ]
        if backendName != "PostgreSQL" {
            rows.append(["id": .text("blob"), "s": .blob(Data([0x35])), "u": .null, "ts": .null])
        }
        for row in rows { _ = try await storage.rowStore.insert(table: "cells", values: row) }
        let dataset = try storage.datasetStore
        let datasetID = UUID()
        try await dataset.createDataset(id: datasetID, schema: DatasetSchema(columns: columns), indexes: [])
        try await dataset.appendRows(id: datasetID, rows: rows)
        let text = StoragePredicate.isText(Column(table: "cells", name: "s"))
        let uuid = StoragePredicate.isText(Column(table: "cells", name: "u"))
        let timestamp = StoragePredicate.isText(Column(table: "cells", name: "ts"))
        let other = backendName == "PostgreSQL" ? ["absent", "null"] : ["absent", "blob", "null"]
        let notText = backendName == "PostgreSQL" ? ["absent", "empty", "null"] : ["absent", "blob", "empty", "null"]
        let cases: [(StoragePredicate, [String])] = [
            (text, ["empty", "text"]), (.not(text), other),
            (uuid, ["text"]), (.not(uuid), notText),
            (timestamp, ["text"]), (.not(timestamp), notText)
        ]
        for (predicate, expected) in cases {
            let rowHits = try await storage.rowStore.query(table: "cells", where: predicate)
            #expect(Self.sortedTexts(rowHits, "id") == expected, "\(backendName): row store \(predicate)")
            let datasetHits = try await dataset.queryRows(
                id: datasetID, predicate: predicate, orderBy: [], limit: nil, offset: nil, columns: nil)
            #expect(Self.sortedTexts(datasetHits, "id") == expected, "\(backendName): dataset store \(predicate)")
        }
        let missing = StoragePredicate.isText(Column(table: "cells", name: "missing"))
        let wrong = StoragePredicate.isText(Column(table: "cells", name: "n"))
        let datasetActual = backendName == "SQLite" ? "INTEGER" : "int"
        let refusals: [(String, StoragePredicate, String, Bool)] = [
            ("cells", missing, "missing", false), ("cells", .and([.isTrue, missing]), "missing", false),
            ("cells", .not(missing), "missing", false), ("cells", wrong, "n", true),
            ("cells", .and([.isTrue, wrong]), "n", true), ("cells", .not(wrong), "n", true),
            ("nowhere", text, "s", false)
        ]
        for (table, predicate, column, mismatch) in refusals {
            do {
                _ = try await storage.rowStore.count(table: table, where: predicate)
                Issue.record("\(backendName): row store accepted \(predicate) on \(table)")
            } catch let error as StorageError {
                if mismatch {
                    #expect(error == .typeMismatch(column: column, expected: .text, actual: "int"))
                } else {
                    #expect(error == .undeclaredColumn(table: table, column: column))
                }
            }
            guard table == "cells" else { continue }
            do {
                _ = try await dataset.queryRows(id: datasetID, predicate: predicate, orderBy: [], limit: nil, offset: nil, columns: nil)
                Issue.record("\(backendName): dataset store accepted \(predicate)")
            } catch let error as StorageError {
                if mismatch {
                    #expect(error == .typeMismatch(column: column, expected: .text, actual: datasetActual))
                } else {
                    #expect(error == .undeclaredColumn(table: datasetTableName(datasetID), column: column))
                }
            }
        }
        try await dataset.dropDataset(id: datasetID)
    }
}
