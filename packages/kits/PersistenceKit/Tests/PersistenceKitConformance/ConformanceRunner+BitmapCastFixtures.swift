import Foundation
import PersistenceKit
import Testing

extension ConformanceRunner {
    public func bitmapCastFixtures() async throws {
        let columns: [ColumnDeclaration] = [.text("id"), .int("b", nullable: true)]
        let schema = SchemaDeclaration(kitID: "BitmapCast", version: 1, tables: [
            TableDeclaration(name: "cells", columns: columns, primaryKey: ["id"])
        ])
        let storage = try await factory()
        try await storage.open(schema: schema)
        defer { Task { await storage.close() } }
        let rows: [[String: TypedValue]] = [
            ["id": .text("neg"), "b": .text("  -12abc")],
            ["id": .text("abc"), "b": .text("abc")],
            ["id": .text("seven"), "b": .text("7xyz")],
            ["id": .text("hex"), "b": .text("0x1A")],
            ["id": .text("blob"), "b": .blob(Data([0x35]))],
            ["id": .text("posfloat"), "b": .float(3.9)],
            ["id": .text("negfloat"), "b": .float(-1.9)],
            ["id": .text("huge"), "b": .float(1e20)],
            ["id": .text("integer"), "b": .int(6)],
            ["id": .text("null"), "b": .null],
            ["id": .text("absent")]
        ]
        for row in rows {
            _ = try await storage.rowStore.insert(table: "cells", values: row)
        }
        let dataset = try storage.datasetStore
        let datasetID = UUID()
        try await dataset.createDataset(id: datasetID, schema: DatasetSchema(columns: columns), indexes: [])
        try await dataset.appendRows(id: datasetID, rows: rows)
        let col = Column(table: "cells", name: "b")
        let vectors: [(StoragePredicate, [String])] = [
            (.bitmaskAll(col, mask: 4), ["blob", "huge", "integer", "neg", "negfloat", "seven"]),
            (.bitmaskAny(col, mask: 2), ["huge", "integer", "negfloat", "posfloat", "seven"]),
            (.bitmaskNone(col, mask: 4), ["abc", "hex", "posfloat"]),
            (.bitwiseEq(col, expected: 5, mask: 7), ["blob"])
        ]
        for (predicate, expected) in vectors {
            let rowHits = try await storage.rowStore.query(table: "cells", where: predicate)
            #expect(Self.sortedTexts(rowHits, "id") == expected, "\(backendName): row store \(predicate)")
            let datasetHits = try await dataset.queryRows(
                id: datasetID, predicate: predicate, orderBy: [], limit: nil, offset: nil, columns: nil)
            #expect(Self.sortedTexts(datasetHits, "id") == expected, "\(backendName): dataset store \(predicate)")
        }
        try await dataset.dropDataset(id: datasetID)
    }
}
