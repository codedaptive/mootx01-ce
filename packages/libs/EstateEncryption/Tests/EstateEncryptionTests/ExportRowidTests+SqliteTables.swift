// ExportRowidTests+SqliteTables.swift
//
// The export's ROWID PASS and the engine's own tables: the `sqlite_` exclusion (vector 15 and its
// name and writable-schema halves), the AUTOINCREMENT sequence (vector 16), and a forged
// upper-case table type (vector 17). Default lane.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

extension ExportRowidTests {
    /// Vector 15. Three tables, each with one index, so the pass leaves all three
    /// alone. `ANALYZE` writes one `sqlite_stat1` row per index, and the DELETE
    /// removes the row at rowid 2. `sqlite_stat1` has no index and no INTEGER
    /// PRIMARY KEY, so without the `sqlite_` exclusion the pass would rewrite it,
    /// and its rows would take the source's rowids 1 and 3. The copy must hold
    /// rowids 1 and 2 instead: the table was not rewritten, and the engine's
    /// numbering stands. Its remaining rows must equal the source's in rowid order.
    @Test func v15_analyzedStatTableIsNeverRewritten() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE t1(k INTEGER, v TEXT);",
            "CREATE INDEX t1_k ON t1(k);",
            "CREATE TABLE t2(k INTEGER, v TEXT);",
            "CREATE INDEX t2_k ON t2(k);",
            "CREATE TABLE t3(k INTEGER, v TEXT);",
            "CREATE INDEX t3_k ON t3(k);",
            "INSERT INTO t1(k, v) VALUES (1,'a'),(2,'b');",
            "INSERT INTO t2(k, v) VALUES (1,'c'),(2,'d');",
            "INSERT INTO t3(k, v) VALUES (1,'e'),(2,'f');",
            "ANALYZE;",
            "DELETE FROM sqlite_stat1 WHERE rowid = 2;",
        ])
        defer { fixture.discard() }
        let stat = "SELECT tbl, idx, stat FROM sqlite_stat1 ORDER BY rowid"
        let sourceRowids = try fixture.sourceRows("SELECT rowid FROM sqlite_stat1 ORDER BY rowid")
        let sourceStat = try fixture.sourceRows(stat)
        let copyRowids = try fixture.copyRows("SELECT rowid FROM sqlite_stat1 ORDER BY rowid")
        let copyStat = try fixture.copyRows(stat)
        #expect(sourceRowids == [[.int(1)], [.int(3)]], "premise: the DELETE leaves rowids 1 and 3")
        #expect(copyRowids == [[.int(1)], [.int(2)]], "the statistics table keeps the engine's numbering")
        #expect(copyStat == sourceStat)
    }

    /// Vector 15, the name half. The `sqlite_` exclusion is a name test, so it is
    /// sound only if no user table can hold such a name on an ordinary
    /// connection. SQLite refuses `CREATE TABLE SQLITE_x` there, whatever the
    /// letter case, so the upper-case path of the exclusion is not reachable by
    /// a user table in this setup. The refusal is the engine's message for the
    /// reserved name.
    @Test func v15b_upperCaseSqlitePrefixIsRefusedForAUserTable() throws {
        let fixture = try RowidExport.makeSource(setup: ["CREATE TABLE plain(v);"])
        defer { fixture.discard() }
        let db = try Migrator.openRaw(path: fixture.source.path)
        defer { sqlite3_close_v2(db) }
        var refusal: String?
        do {
            try Migrator.exec(db, sql: "CREATE TABLE SQLITE_x(v);", step: "create")
            Issue.record("the engine must refuse a user table named SQLITE_x")
        } catch let Migrator.MigrationError.sqlite(_, detail) {
            refusal = detail
        }
        #expect(
            refusal == "object name reserved for internal use: SQLITE_x",
            "refusal: \(refusal ?? "none")")
    }

    /// Vector 15, the writable-schema path. `PRAGMA writable_schema` lets a user
    /// table take an `sqlite_` name, so the exclusion is reachable from a source
    /// the engine refuses on an ordinary connection (vector 15b). This pins what
    /// the export does with such a table. It succeeds, and the values come
    /// through. The pass skips the table, so `sqlcipher_export`'s numbering
    /// stands and the gap closes: the rowids are renumbered. That renumbering is
    /// the residual for this path, flagged for a ruling.
    @Test func v15c_writableSchemaSqlitePrefixReachesTheExclusion() throws {
        let fixture = try RowidExport.make(setup: [
            "PRAGMA writable_schema = ON;",
            "CREATE TABLE SQLITE_x(v TEXT);",
            "INSERT INTO SQLITE_x(v) VALUES ('a'),('b'),('c'),('d');",
            "DELETE FROM SQLITE_x WHERE rowid = 2;",
            "PRAGMA writable_schema = OFF;",
        ])
        defer { fixture.discard() }
        let query = "SELECT _rowid_, v FROM SQLITE_x ORDER BY _rowid_"
        let source = try fixture.sourceRows(query)
        let copy = try fixture.copyRows(query)
        #expect(source == [
            [.int(1), .text("a")],
            [.int(3), .text("c")],
            [.int(4), .text("d")],
        ], "premise: the setup leaves rowids 1, 3 and 4")
        #expect(copy == [
            [.int(1), .text("a")],
            [.int(2), .text("c")],
            [.int(3), .text("d")],
        ], "the pass skips an sqlite_-named table, so the engine renumbers its rows")
    }

    /// Vector 16, AUTOINCREMENT. The INTEGER PRIMARY KEY makes the table ineligible
    /// for the pass, so the copy keeps its ids from `sqlcipher_export`. The DELETE
    /// removes the highest id. The source's `sqlite_sequence` keeps the high-water
    /// mark 4, and the copy must keep it too, so an insert on the copy does not
    /// reuse id 4.
    @Test func v16_autoincrementCopyKeepsItsIdsAndHighWaterMark() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE ai(id INTEGER PRIMARY KEY AUTOINCREMENT, v TEXT);",
            "INSERT INTO ai(v) VALUES ('a'),('b'),('c'),('d');",
            "DELETE FROM ai WHERE id = 4;",
        ])
        defer { fixture.discard() }
        let rows = "SELECT rowid, id, v FROM ai ORDER BY rowid"
        let sequence = "SELECT name, seq FROM sqlite_sequence WHERE name = 'ai'"
        let sourceSequence = try fixture.sourceRows(sequence)
        let sourceTable = try fixture.sourceRows(rows)
        let copyTable = try fixture.copyRows(rows)
        let copySequence = try fixture.copyRows(sequence)
        #expect(sourceSequence == [[.text("ai"), .int(4)]], "premise: the source's high-water mark is 4")
        #expect(sourceTable == [
            [.int(1), .int(1), .text("a")],
            [.int(2), .int(2), .text("b")],
            [.int(3), .int(3), .text("c")],
        ], "premise: the setup leaves ids 1 to 3")
        #expect(copyTable == sourceTable)
        #expect(copySequence == sourceSequence)
    }

    /// Vector 17, writable_schema with an uppercase table type. The forgery rewrites
    /// the stored type of `t` from `table` to `TABLE`. The rowid pass selects tables
    /// with `type = 'table'`, which is case-sensitive, so the pass's table list does
    /// not contain `t`. The export must still fail at step `rowid`, and a failed
    /// export must leave no copy or sibling file and must not change the source.
    @Test func v17_writableSchemaUpperCaseTableTypeFailsAndLeavesNoCopy() throws {
        let fixture = try RowidExport.makeSource(setup: [
            "CREATE TABLE t (a, b);",
            "INSERT INTO t (a, b) VALUES (1, 'x'), (2, 'y');",
            "PRAGMA writable_schema = ON;",
            "UPDATE sqlite_master SET type = 'TABLE' WHERE name = 't';",
            "PRAGMA writable_schema = OFF;",
        ])
        defer { fixture.discard() }
        let before = try Data(contentsOf: fixture.source)
        let failure = fixture.exportSQLiteFailure()
        #expect(failure?.step == "rowid",
                "the export must fail at step rowid, got \(String(describing: failure))")
        for suffix in ["", "-wal", "-shm", "-journal"] {
            let path = fixture.copy.path + suffix
            #expect(!FileManager.default.fileExists(atPath: path), "\(path) was left behind")
        }
        #expect(try Data(contentsOf: fixture.source) == before, "the source's bytes changed")
    }
}
