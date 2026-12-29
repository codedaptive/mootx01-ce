// ConformanceRunner+Like.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - LIKE fixtures

    /// The text values every LIKE vector runs over, one per row.
    static let likeRows: [String] = [
        "abc", "aXc", "ac", "abbc", "a%c", "a_c", "ABC", "a\\c", "a\nc", "a!c", "Éa", "éa", "100%", "x"
    ]

    /// LIKE vectors: (pattern, escape, the values it matches). One rule on
    /// every backend: `_` is one character (newline included), `%` any run
    /// (newline included), ASCII letters compare case-insensitively, every
    /// other character exactly, and with an escape set the escape makes the
    /// next character literal (checked before the wildcards; a dangling escape
    /// matches nothing).
    static let likeVectors: [(pattern: String, escape: Unicode.Scalar?, matches: [String])] = [
        ("a_c", nil, ["a\nc", "a!c", "a%c", "ABC", "a\\c", "aXc", "a_c", "abc"]),
        ("a%c", nil, ["a\nc", "a!c", "a%c", "ABC", "a\\c", "aXc", "a_c", "abbc", "abc", "ac"]),
        ("abc", nil, ["ABC", "abc"]),
        ("É%", nil, ["Éa"]),
        ("a\\c", nil, ["a\\c"]),
        ("a!%c", "!", ["a%c"]),
        ("a!_c", "!", ["a_c"]),
        ("%!%", "!", ["100%"]),
        ("%!%%", "!", ["100%", "a%c"]),
        ("a!!c", "!", ["a!c"]),
        ("abc!", "!", []),
        ("a_c", "_", ["ac"]),
        ("A\\%C", "\\", ["a%c"])
    ]

    /// Every value of `column` in `rows`, sorted by UTF-8 bytes.
    static func sortedTexts(_ rows: [StorageRow], _ column: String) -> [String] {
        rows.map { row -> String in
            guard case .text(let t) = row[column] ?? .null else { return "<not text>" }
            return t
        }.sorted { Array($0.utf8).lexicographicallyPrecedes(Array($1.utf8)) }
    }

    /// LIKE fixtures — every vector in `likeVectors` returns the same rows on
    /// the row store and on the dataset store, on every backend.
    func likeFixtures() async throws {
        let storage = try await factory()
        try await storage.open(schema: Self.testSchema)
        defer { Task { await storage.close() } }

        for text in Self.likeRows {
            _ = try await storage.rowStore.insert(
                table: "items",
                values: [
                    "id": .uuid(UUID()),
                    "flags": .bitmap(0),
                    "name": .text(text),
                    "count": .int(0),
                    "created": .timestamp(Date())
                ]
            )
        }

        let dataset = try storage.datasetStore
        let datasetID = UUID()
        try await dataset.createDataset(
            id: datasetID, schema: DatasetSchema(columns: [.text("name")]), indexes: [])
        try await dataset.appendRows(id: datasetID, rows: Self.likeRows.map { ["name": .text($0)] })

        let col = Column(table: "items", name: "name")
        for vector in Self.likeVectors {
            let expected = vector.matches.sorted { Array($0.utf8).lexicographicallyPrecedes(Array($1.utf8)) }
            let predicate = StoragePredicate.like(col, vector.pattern, escape: vector.escape)
            let rowHits = try await storage.rowStore.query(table: "items", where: predicate)
            #expect(Self.sortedTexts(rowHits, "name") == expected,
                    "\(backendName): row store LIKE \(vector.pattern.debugDescription) escape \(String(describing: vector.escape))")
            let datasetHits = try await dataset.queryRows(
                id: datasetID, predicate: predicate, orderBy: [], limit: nil, offset: nil, columns: nil)
            #expect(Self.sortedTexts(datasetHits, "name") == expected,
                    "\(backendName): dataset store LIKE \(vector.pattern.debugDescription) escape \(String(describing: vector.escape))")
        }

        // A substring search for a caller-supplied literal: escapeLikeLiteral
        // keeps its `%` from acting as a wildcard.
        let containsPercent = StoragePredicate.like(
            col, "%" + StoragePredicate.escapeLikeLiteral("%", escape: "\\") + "%", escape: "\\")
        let percentHits = try await storage.rowStore.query(table: "items", where: containsPercent)
        #expect(Self.sortedTexts(percentHits, "name") == ["100%", "a%c"], "\(backendName): escaped substring")
        try await dataset.dropDataset(id: datasetID)
    }
}
