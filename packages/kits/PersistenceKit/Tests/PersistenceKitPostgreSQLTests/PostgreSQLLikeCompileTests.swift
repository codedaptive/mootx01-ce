// PostgreSQLLikeCompileTests.swift
//
// How `StoragePredicate.like` compiles for PostgreSQL. No server needed: the
// compiler is pure. The rows it returns on a live server are checked by the
// conformance runner's LIKE fixtures.

import Testing
import PersistenceKit
@testable import PersistenceKitPostgreSQL

struct PostgreSQLLikeCompileTests {
    @Test func patternFoldsLiteralsAndEscapesWithBackslash() {
        #expect(PostgreSQLPredicateCompiler.postgresLikePattern("A_c%", escape: nil) == "a_c%")
        #expect(PostgreSQLPredicateCompiler.postgresLikePattern("a\\c", escape: nil) == "a\\\\c")
        #expect(PostgreSQLPredicateCompiler.postgresLikePattern("a!%c!_!!", escape: "!") == "a\\%c\\_!")
        #expect(PostgreSQLPredicateCompiler.postgresLikePattern("abc!", escape: "!") == nil)
        #expect(PostgreSQLPredicateCompiler.postgresLikePattern("a_c", escape: "_") == "ac")
        #expect(PostgreSQLPredicateCompiler.postgresLikePattern("ÉA%", escape: nil) == "Éa%")
    }

    @Test func likeCompilesToAFoldedColumnWithABackslashEscape() throws {
        let compiled = try PostgreSQLPredicateCompiler.compile(
            .like(Column(table: "t", name: "name"), "A%", escape: "!"))
        #expect(compiled.sql
            == "translate(\"name\", 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', 'abcdefghijklmnopqrstuvwxyz') LIKE $1 ESCAPE '\\'")
        #expect(compiled.bindings.count == 1)
    }

    @Test func aDanglingEscapeCompilesToFalseAndBindsNothing() throws {
        let compiled = try PostgreSQLPredicateCompiler.compile(
            .like(Column(table: "t", name: "name"), "abc!", escape: "!"))
        #expect(compiled.sql == "FALSE")
        #expect(compiled.bindings.isEmpty)
    }
}
