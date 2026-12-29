// PostgreSQLObserverTests+InternalUnits.swift
//
// PostgreSQLObserverTests: the change buffer and the row-key rules, reached through
// @testable import
// (PostgreSQLObserverTests.swift holds the suite and its traits).

@testable import PersistenceKitPostgreSQL
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLObserverTests {
    // MARK: - Internal units (reached through @testable import)

    /// T3 (R3, SPEC B-11). The per-transaction change buffer hands its changes out
    /// once, in record order, and discarding it drops everything recorded. Server-free.
    @Test func postgresChangeBufferFlushesInOrderAndDiscardDropsAll() {
        let k1 = UUID(), k2 = UUID()
        var buffer = PostgreSQLChangeBuffer()
        buffer.record(.row(TableChange(table: "t1", event: .insert, rowKey: k1)))
        buffer.record(.blob(BlobChange(key: "h1", event: .put)))
        buffer.record(.row(TableChange(table: "t1", event: .update, rowKey: k2)))
        let flushed = buffer.drain().map(pgObserverDescribe)
        #expect(flushed == [
            "row t1 insert \(k1.uuidString)",
            "blob h1 put",
            "row t1 update \(k2.uuidString)",
        ], "the drain must yield the three recorded changes in order; got \(flushed)")
        #expect(buffer.drain().isEmpty, "a second drain must find the buffer empty")

        buffer.record(.row(TableChange(table: "t1", event: .insert, rowKey: UUID())))
        buffer.record(.blob(BlobChange(key: "h2", event: .delete)))
        buffer.discard()
        #expect(buffer.drain().isEmpty, "a discarded buffer must deliver nothing")
    }

    /// T4 (R1, SPEC B-11). The row key a PostgreSQL write reports follows the SQLite
    /// DELETE rule, for a single-column primary key, a composite one, and none. An
    /// integer identifies its row only on a single key declared `.int` (the
    /// `integerRowKey` shared vectors); the declared type decides, not INT8 storage.
    /// A nil key means no change is emitted for that row. Server-free.
    @Test func postgresReturnedRowKeyFollowsPrimaryKeyRule() throws {
        let uuidText = "6f1c2c1e-1b7a-4c1e-9d55-2f6f1d8e9a01"
        let fromText = try #require(UUID(uuidString: uuidText))
        let u = UUID()
        let textKey: [ColumnDeclaration] = [.text("id")]
        let intKey: [ColumnDeclaration] = [.int("id")]
        let pair: [ColumnDeclaration] = [.int("a"), .int("b")]
        let rows: [([String], [ColumnDeclaration], TypedValue, RowKey?, String)] = [
            (["id"], textKey, .uuid(u), u, "single key, Uuid value: the value itself"),
            (["id"], textKey, .text(uuidText), fromText, "single key, UUID text: that UUID"),
            (["id"], textKey, .text("abc"), RowKeyDerivation.deterministicRowKey(from: "abc"),
             "single key, other text: the deterministic key of the text"),
            (["id"], textKey, .text(""), nil, "single key, empty text: no change"),
            (["id"], intKey, .int(42), UUID(uuidString: "052187c2-1ba7-5b50-95dd-f38323c2229a"),
             "single key declared int, 42: its integerRowKey vector"),
            (["id"], intKey, .int(-1), UUID(uuidString: "2506ca0c-6230-5fc6-bab0-735ca1f709a4"),
             "single key declared int, -1: its integerRowKey vector"),
            (["id"], [.bitmap("id")], .int(42), nil, "single key declared bitmap, integer: no change"),
            (["id"], textKey, .int(42), nil, "single key declared text, integer: no change"),
            (["id"], [], .int(42), nil, "single key the declaration lacks, integer: no change"),
            (["a", "b"], pair, .text(uuidText), fromText, "composite key, UUID text: that UUID"),
            (["a", "b"], pair, .text("abc"), nil, "composite key, other text: no change"),
            (["a", "b"], pair, .int(1), nil, "composite key, integer: no change"),
            ([], [], .uuid(u), u, "no primary key (row_id), Uuid value: the value itself"),
            ([], [.int("row_id")], .int(7), nil, "no primary key, integer row_id: no change"),
        ]
        for (primaryKey, columns, value, expected, label) in rows {
            #expect(PostgreSQLRowKey.returned(primaryKey: primaryKey, columns: columns, value: value) == expected,
                    "\(label)")
        }
    }

    /// Insert and upsert use the first declared key column, or `row_id` without a
    /// declared key, exactly as SQLite's insert resolver does. Server-free; Rust twin:
    /// `postgres_insert_row_key_follows_row_id_rule`.
    @Test func postgresInsertRowKeyFollowsRowIdRule() throws {
        let text = "a1b2c3d4-e5f6-4789-8abc-def012345678"
        let key = try #require(UUID(uuidString: text))
        let nilKey = try #require(UUID(uuidString: "00000000-0000-0000-0000-000000000000"))
        let decoded: [TypedValue] = [.uuid(key), .text(text), .text(text.uppercased())]
        let minted: [TypedValue?] = [.int(7), .text(""), .text("x"), .null, nil]
        // Keyless rows declare an int row_id and single keys a non-int type, so
        // an integer there still mints: only a single key declared int keys by it.
        let shapes: [([String], [ColumnDeclaration], [TypedValue?])] = [
            ([], [.int("row_id")], minted),
            (["id"], [.bitmap("id")], [.int(7)]),
            (["id"], [.bool("id")], [.int(1)]),
            (["id"], [.text("id")], [.int(7)]),
            (["a", "b"], [.int("a"), .int("b")], []),
        ]
        for (primaryKey, columns, fallbacks) in shapes {
            let column = primaryKey.first ?? "row_id"
            for value in decoded {
                // A different UUID in the other columns catches a resolver choosing
                // row_id or a later composite column instead of the first declared one.
                let values: [String: TypedValue] = ["row_id": .uuid(nilKey), "b": .uuid(nilKey)]
                    .merging([column: value]) { _, written in written }
                #expect(PostgreSQLRowKey.inserted(primaryKey: primaryKey, columns: columns, values: values) == key,
                        "\(primaryKey), \(value): a UUID value or UUID text is the key")
            }
            if primaryKey.count == 1 {
                #expect(PostgreSQLRowKey.inserted(primaryKey: primaryKey, columns: columns, values: [column: .text("abc")])
                            == RowKeyDerivation.deterministicRowKey(from: "abc"),
                        "a single-column non-UUID text key derives deterministically")
            }
            for value in fallbacks {
                let values = value.map { [column: $0] } ?? [:]
                let first = PostgreSQLRowKey.inserted(primaryKey: primaryKey, columns: columns, values: values)
                let second = PostgreSQLRowKey.inserted(primaryKey: primaryKey, columns: columns, values: values)
                #expect(first != nilKey && second != nilKey, "the minted key is non-nil")
                #expect(first != second, "\(columns), \(String(describing: value)): two minted keys differ")
            }
        }
        // A single key declared int derives the integerRowKey v1 shared vectors.
        let integer: [(Int64, String)] = [
            (0, "5ed36dbb-cb13-5a7f-9d8c-995fc7a882ea"),
            (42, "052187c2-1ba7-5b50-95dd-f38323c2229a"),
            (Int64.min, "4a919fb4-3264-59f9-b57d-5c9439bb7213"),
            (Int64.max, "689af5fc-c45f-595b-965c-ae839ec6010d"),
        ]
        for (id, expected) in integer {
            #expect(PostgreSQLRowKey.inserted(primaryKey: ["id"], columns: [.int("id")], values: ["id": .int(id)])
                        == UUID(uuidString: expected),
                    "\(id): the single int key derives its shared vector")
        }
        // A composite key whose first column is not a UUID derives the
        // compositeRowKey v1 shared vectors (V1-V5).
        let composite: [([String: TypedValue], String)] = [
            (["a": .text("a:b"), "b": .text("c")], "f034aecf-4a88-53b0-ab87-312a99011d76"),
            (["a": .text("a"), "b": .text("b:c")], "7d3c3c19-8765-56ba-a329-ae829c64183d"),
            (["a": .int(1), "b": .text("x")], "85a52f05-7496-5151-9298-78a7e5fa6bdc"),
            (["a": .text("1"), "b": .text("x")], "9fae755d-a925-57f5-a327-5aed0853fd63"),
            (["a": .text("x")], "f472e2de-1167-5070-aee9-e2200579ab2c"),
            (["a": .text("x"), "b": .null], "f472e2de-1167-5070-aee9-e2200579ab2c"),
        ]
        for (values, expected) in composite {
            #expect(PostgreSQLRowKey.inserted(primaryKey: ["a", "b"], columns: [.int("a"), .text("b")], values: values)
                        == UUID(uuidString: expected),
                    "\(values): the composite key derives its shared vector")
        }
    }

    /// T5 (R6, K-428, SPEC B-11). The key a dataset appendRows change carries follows
    /// the SQLite dataset rule: a Uuid row_id, or UUID text, is the key. Any other
    /// row_id, or none, gets a random key, never one derived from its text. The
    /// return type is not optional, so "some key" is checked as a key that differs
    /// between calls. Server-free.
    @Test func postgresDatasetRowKeyFollowsRowIdRule() throws {
        let uuidText = "6f1c2c1e-1b7a-4c1e-9d55-2f6f1d8e9a01"
        let fromText = try #require(UUID(uuidString: uuidText))
        let u = UUID()
        #expect(PostgreSQLRowKey.datasetRow(rowID: TypedValue.uuid(u)) == u,
                "a Uuid row_id is the key")
        #expect(PostgreSQLRowKey.datasetRow(rowID: TypedValue.text(uuidText)) == fromText,
                "UUID text row_id is that UUID")
        let firstText = PostgreSQLRowKey.datasetRow(rowID: TypedValue.text("x"))
        let secondText = PostgreSQLRowKey.datasetRow(rowID: TypedValue.text("x"))
        #expect(firstText != secondText,
                "a non-UUID row_id gets a random key: two calls must differ")
        #expect(firstText != RowKeyDerivation.deterministicRowKey(from: "x"),
                "a non-UUID row_id must not be the deterministic key of its text")
        let missingA = PostgreSQLRowKey.datasetRow(rowID: nil)
        let missingB = PostgreSQLRowKey.datasetRow(rowID: nil)
        #expect(missingA != missingB, "a missing row_id gets a random key: two calls must differ")
    }
}
