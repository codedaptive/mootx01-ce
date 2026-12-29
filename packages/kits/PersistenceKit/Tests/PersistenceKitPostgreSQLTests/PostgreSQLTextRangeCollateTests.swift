import Testing
import PersistenceKit
@testable import PersistenceKitPostgreSQL

struct PostgreSQLTextRangeCollateTests {
    private let schema = SchemaDeclaration(kitID: "TextRangeCollate", version: 1, tables: [
        TableDeclaration(
            name: "items", columns: [.text("label"), .int("number")], primaryKey: ["label"],
            generatedColumns: [
                GeneratedColumn(name: "generated_label", type: .text, expression: .column("label"))
            ])
    ])

    @Test func rangeOnDeclaredTextColumnCompilesWithCollateC() throws {
        let label = Column(table: "items", name: "label")
        let cases: [(StoragePredicate, String)] = [
            (.lt(label, .text("z")), "\"label\" COLLATE \"C\" < $1"),
            (.lte(label, .text("z")), "\"label\" COLLATE \"C\" <= $1"),
            (.gt(label, .text("z")), "\"label\" COLLATE \"C\" > $1"),
            (.gte(label, .text("z")), "\"label\" COLLATE \"C\" >= $1"),
        ]
        for (predicate, expected) in cases {
            var bindings: [TypedValue] = []
            let sql = try PostgreSQLRowStore.rowWhereSQL(
                predicate, schema: schema, table: "items", startIndex: 1, bindings: &bindings)
            #expect(sql == expected)
            #expect(bindings == [.text("z")])
        }

        var updateBindings: [TypedValue] = [.text("set"), .int(42)]
        let updateSQL = try PostgreSQLRowStore.rowWhereSQL(
            .gt(label, .text("a")), schema: schema, table: "items", startIndex: 3, bindings: &updateBindings)
        #expect(updateSQL == "\"label\" COLLATE \"C\" > $3")
        #expect(updateBindings == [.text("set"), .int(42), .text("a")])
    }

    @Test func rangeOnGeneratedTextColumnCompilesWithCollateC() throws {
        var bindings: [TypedValue] = []
        let sql = try PostgreSQLRowStore.rowWhereSQL(
            .gt(Column(table: "items", name: "generated_label"), .text("Z")),
            schema: schema, table: "items", startIndex: 1, bindings: &bindings)
        #expect(sql == "\"generated_label\" COLLATE \"C\" > $1")
        #expect(bindings == [.text("Z")])
    }

    @Test func rangeInsideAndOrNotCompilesWithCollateC() throws {
        let label = Column(table: "items", name: "label")
        let number = Column(table: "items", name: "number")
        var bindings: [TypedValue] = []
        let sql = try PostgreSQLRowStore.rowWhereSQL(
            .and([
                .eq(number, .int(7)),
                .or([.lt(label, .text("a")), .not(.gte(label, .text("z")))]),
                .gt(number, .int(1)),
            ]), schema: schema, table: "items", startIndex: 1, bindings: &bindings)
        #expect(sql == "(\"number\" = $1 AND (\"label\" COLLATE \"C\" < $2 OR (NOT \"label\" COLLATE \"C\" >= $3)) AND \"number\" > $4)")
        #expect(bindings == [.int(7), .text("a"), .text("z"), .int(1)])
    }

    @Test func rangeOnNonTextColumnCompilesWithoutCollate() throws {
        let number = Column(table: "items", name: "number")
        let cases: [(StoragePredicate, String)] = [
            (.lt(number, .int(7)), "\"number\" < $1"),
            (.lte(number, .int(7)), "\"number\" <= $1"),
            (.gt(number, .int(7)), "\"number\" > $1"),
            (.gte(number, .int(7)), "\"number\" >= $1"),
        ]
        for (predicate, expected) in cases {
            var bindings: [TypedValue] = []
            let sql = try PostgreSQLRowStore.rowWhereSQL(
                predicate, schema: schema, table: "items", startIndex: 1, bindings: &bindings)
            #expect(sql == expected)
            #expect(bindings == [.int(7)])
        }
    }

    @Test func rangeOnUndeclaredColumnOrTableCompilesWithoutCollate() throws {
        var bindings: [TypedValue] = []
        let undeclaredColumn = try PostgreSQLRowStore.rowWhereSQL(
            .lt(Column(table: "items", name: "unknown"), .text("z")),
            schema: schema, table: "items", startIndex: 1, bindings: &bindings)
        #expect(undeclaredColumn == "\"unknown\" < $1")
        #expect(bindings == [.text("z")])

        bindings = []
        let undeclaredTable = try PostgreSQLRowStore.rowWhereSQL(
            .gte(Column(table: "unknown_table", name: "label"), .text("a")),
            schema: schema, table: "unknown_table", startIndex: 1, bindings: &bindings)
        #expect(undeclaredTable == "\"label\" >= $1")
        #expect(bindings == [.text("a")])

        bindings = []
        let noSchema = try PostgreSQLRowStore.rowWhereSQL(
            .gt(Column(table: "items", name: "label"), .text("b")),
            schema: nil, table: "items", startIndex: 1, bindings: &bindings)
        #expect(noSchema == "\"label\" > $1")
        #expect(bindings == [.text("b")])
    }

    @Test func equalityInAndLikeOnTextColumnCompileUnchanged() throws {
        let label = Column(table: "items", name: "label")
        var bindings: [TypedValue] = []
        let sql = try PostgreSQLRowStore.rowWhereSQL(
            .and([
                .eq(label, .text("A")),
                .neq(label, .text("B")),
                .in(label, [.text("C"), .text("D")]),
                .like(label, "A%", escape: nil),
            ]), schema: schema, table: "items", startIndex: 1, bindings: &bindings)
        #expect(sql == "(\"label\" = $1 AND \"label\" <> $2 AND \"label\" IN ($3, $4) AND translate(\"label\", 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', 'abcdefghijklmnopqrstuvwxyz') LIKE $5 ESCAPE '\\')")
        #expect(bindings == [.text("A"), .text("B"), .text("C"), .text("D"), .text("a%")])
    }

    @Test func rowWhereSQLPreservesPlaceholdersAndLiteralsAfterSetBinds() throws {
        let cases: [(StoragePredicate, Int, [TypedValue], String, [TypedValue])] = [
            (.and((1...10).map { .eq(Column(table: "items", name: "c\($0)"), .int(Int64($0))) }),
             2, [.text("set")],
             "(\"c1\" = $2 AND \"c2\" = $3 AND \"c3\" = $4 AND \"c4\" = $5 AND \"c5\" = $6 AND \"c6\" = $7 AND \"c7\" = $8 AND \"c8\" = $9 AND \"c9\" = $10 AND \"c10\" = $11)",
             [.text("set"), .int(1), .int(2), .int(3), .int(4), .int(5), .int(6), .int(7), .int(8), .int(9), .int(10)]),
            (.and([.eq(Column(table: "items", name: "a"), .int(5)),
                   .literal(.eq(Column(table: "items", name: "b"), .text("x$1")))]),
             3, [.text("set"), .int(42)], "(\"a\" = $3 AND (\"b\" = 'x$1'))",
             [.text("set"), .int(42), .int(5)]),
            (.isNull(Column(table: "items", name: "col")), 3, [.text("set"), .int(42)],
             "\"col\" IS NULL", [.text("set"), .int(42)]),
        ]
        for (predicate, startIndex, initial, expectedSQL, expectedBindings) in cases {
            var bindings = initial
            let sql = try PostgreSQLRowStore.rowWhereSQL(
                predicate, schema: schema, table: "items", startIndex: startIndex, bindings: &bindings)
            #expect(sql == expectedSQL)
            #expect(bindings == expectedBindings)
        }
    }

    @Test func renderDatasetPredicatePreservesPlaceholdersAndLiteralsAfterSetBinds() throws {
        let cases: [(StoragePredicate, Int, [TypedValue], String, [TypedValue])] = [
            (.and((1...10).map { .eq(Column(table: "items", name: "c\($0)"), .int(Int64($0))) }),
             2, [.text("set")],
             "(\"c1\" = $2 AND \"c2\" = $3 AND \"c3\" = $4 AND \"c4\" = $5 AND \"c5\" = $6 AND \"c6\" = $7 AND \"c7\" = $8 AND \"c8\" = $9 AND \"c9\" = $10 AND \"c10\" = $11)",
             [.text("set"), .int(1), .int(2), .int(3), .int(4), .int(5), .int(6), .int(7), .int(8), .int(9), .int(10)]),
            (.and([.eq(Column(table: "items", name: "a"), .int(5)),
                   .literal(.eq(Column(table: "items", name: "b"), .text("x$1")))]),
             3, [.text("set"), .int(42)], "(\"a\" = $3 AND (\"b\" = 'x$1'))",
             [.text("set"), .int(42), .int(5)]),
            (.isNull(Column(table: "items", name: "col")), 3, [.text("set"), .int(42)],
             "\"col\" IS NULL", [.text("set"), .int(42)]),
        ]
        for (predicate, startIndex, initial, expectedSQL, expectedBindings) in cases {
            var bindings = initial
            let sql = try renderDatasetPredicate(predicate, startIndex: startIndex, bindings: &bindings)
            #expect(sql == expectedSQL)
            #expect(bindings == expectedBindings)
        }
    }

    @Test func literalRangeOnTextColumnCompilesUnchanged() throws {
        var bindings: [TypedValue] = []
        let sql = try PostgreSQLRowStore.rowWhereSQL(
            .literal(.gt(Column(table: "items", name: "label"), .text("O'Reilly"))),
            schema: schema, table: "items", startIndex: 1, bindings: &bindings)
        #expect(sql == "(\"label\" > 'O''Reilly')")
        #expect(bindings.isEmpty)
    }
}
