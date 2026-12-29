// ExportRowidTests.swift
//
// The encrypted copy keeps the rowids of every keyless, index-less table.
// `sqlcipher_export` writes the copy's rows without their rowids, so the engine
// assigns fresh ones and a gap left by a DELETE closes: rowids 1, 3, 4 come out
// as 1, 2, 3. The ROWID PASS in `exportEncryptedCopy` re-inserts those tables
// with explicit rowids, in ascending order, after `sqlcipher_export` has run.
//
// This file holds vectors 1 to 5 and 7 to 10, which pin the pass and its
// exclusions: the rowids it keeps and the tables it leaves alone. The trigger
// log (vector 6) is in ExportRowidTests+Triggers.swift, the byte-faithful rule
// (vectors 11 to 14) in ExportRowidTests+ByteFaithful.swift, and the `sqlite_`
// exclusion, the AUTOINCREMENT sequence and the forged table type (vectors 15 to
// 17) in ExportRowidTests+SqliteTables.swift. Default lane.

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

@Suite("Export keeps rowids (R-76)")
struct ExportRowidTests {
    /// Vector 1. The DELETE leaves a gap at rowid 2. The copy must keep rowids
    /// 1, 3 and 4 and the values in them. Without the pass the engine renumbers
    /// the copy's rows to 1, 2 and 3.
    @Test func v01_keylessTableKeepsItsRowidsAcrossADeletedGap() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE r(v TEXT);",
            "INSERT INTO r(v) VALUES ('a'),('b'),('c'),('d');",
            "DELETE FROM r WHERE rowid = 2;",
        ])
        defer { fixture.discard() }
        let copy = try fixture.copyRows("SELECT _rowid_, v FROM r ORDER BY _rowid_")
        #expect(copy == [
            [.int(1), .text("a")],
            [.int(3), .text("c")],
            [.int(4), .text("d")],
        ])
    }

    /// Vector 2, a control. An INTEGER PRIMARY KEY is the rowid, so its ids
    /// already survive the copy. The pass excludes such tables (criterion d).
    @Test func v02_integerPrimaryKeyKeepsItsIdsAcrossADeletedGap() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE ipk(id INTEGER PRIMARY KEY, v TEXT);",
            "INSERT INTO ipk(id, v) VALUES (1,'a'),(2,'b'),(3,'c'),(4,'d');",
            "DELETE FROM ipk WHERE id = 2;",
        ])
        defer { fixture.discard() }
        let copy = try fixture.copyRows("SELECT id, v FROM ipk ORDER BY id")
        #expect(copy == [
            [.int(1), .text("a")],
            [.int(3), .text("c")],
            [.int(4), .text("d")],
        ])
    }

    /// Vector 3, a control. An indexed table keeps its rowids through the copy.
    /// The pass leaves indexed tables alone (criterion c), so this pins the
    /// engine's own behaviour for them.
    @Test func v03_indexedTableKeepsItsRowidsAcrossADeletedGap() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE idx(v TEXT);",
            "CREATE INDEX idx_v ON idx(v);",
            "INSERT INTO idx(v) VALUES ('a'),('b'),('c'),('d');",
            "DELETE FROM idx WHERE rowid = 2;",
        ])
        defer { fixture.discard() }
        let copy = try fixture.copyRows("SELECT _rowid_, v FROM idx ORDER BY _rowid_")
        #expect(copy == [
            [.int(1), .text("a")],
            [.int(3), .text("c")],
            [.int(4), .text("d")],
        ])
    }

    /// Vector 4, a control. A WITHOUT ROWID table has no rowid to lose, and the
    /// pass excludes it (criterion a), so the copy must hold exactly the three
    /// rows.
    @Test func v04_withoutRowidTableCopiesEqual() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE wr(k TEXT PRIMARY KEY, v INTEGER) WITHOUT ROWID;",
            "INSERT INTO wr(k, v) VALUES ('a',1),('b',2),('c',3);",
        ])
        defer { fixture.discard() }
        let copy = try fixture.copyRows("SELECT k, v FROM wr ORDER BY k")
        #expect(copy == [
            [.text("a"), .int(1)],
            [.text("b"), .int(2)],
            [.text("c"), .int(3)],
        ])
    }

    /// Vector 5. The table name holds a double quote and a space, so the
    /// export's SQL has to quote it. Keyless and index-less, so the pass applies
    /// to it, and the copy keeps rowids 1, 3 and 4.
    @Test func v05_quotedTableNameKeepsItsRowidsAcrossADeletedGap() throws {
        let name = handQuoted("ds_\"x y")
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE \(name) (v TEXT);",
            "INSERT INTO \(name) (v) VALUES ('a'),('b'),('c'),('d');",
            "DELETE FROM \(name) WHERE rowid = 2;",
        ])
        defer { fixture.discard() }
        let copy = try fixture.copyRows("SELECT _rowid_, v FROM \(name) ORDER BY _rowid_")
        #expect(copy == [
            [.int(1), .text("a")],
            [.int(3), .text("c")],
            [.int(4), .text("d")],
        ])
    }

    /// Vector 7. A column named `rowid` shadows the rowid, so the alias the pass
    /// can use is `_rowid_`. The hidden rowids 1 and 3 must survive, and the
    /// column values `x` and `z` must stay as they are.
    @Test func v07_shadowingColumnNameKeepsTheHiddenRowids() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE shadow(rowid TEXT, v TEXT);",
            "INSERT INTO shadow(rowid, v) VALUES ('x','a'),('y','b'),('z','c');",
            "DELETE FROM shadow WHERE _rowid_ = 2;",
        ])
        defer { fixture.discard() }
        let copy = try fixture.copyRows(#"SELECT _rowid_, "rowid", v FROM shadow ORDER BY _rowid_"#)
        #expect(copy == [
            [.int(1), .text("x"), .text("a")],
            [.int(3), .text("z"), .text("c")],
        ])
    }

    /// Vector 8. A VIRTUAL generated column is computed, not stored. The copy
    /// must keep rowids 1 and 3 and compute `b` as 2 and 6 from `a`.
    @Test func v08_generatedColumnTableKeepsRowidsAndComputedValues() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE gen(a INTEGER, b INTEGER AS (a*2) VIRTUAL);",
            "INSERT INTO gen(a) VALUES (1),(2),(3);",
            "DELETE FROM gen WHERE rowid = 2;",
        ])
        defer { fixture.discard() }
        let copy = try fixture.copyRows("SELECT _rowid_, a, b FROM gen ORDER BY _rowid_")
        #expect(copy == [
            [.int(1), .int(1), .int(2)],
            [.int(3), .int(3), .int(6)],
        ])
    }

    /// Vector 9. Every alias name (`rowid`, `_rowid_`, `oid`) is a column, so no
    /// alias is free. The table is left as `sqlcipher_export` copied it. The
    /// export must succeed, and the two surviving rows must hold their column
    /// values. The rowids are not asserted: this is the documented residual.
    @Test func v09_tableNamingEveryAliasExportsWithItsValues() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE allshadow(rowid TEXT, _rowid_ TEXT, oid TEXT, v TEXT);",
            "INSERT INTO allshadow(rowid, _rowid_, oid, v) VALUES ('r1','s1','o1','a'),('r2','s2','o2','b'),('r3','s3','o3','c');",
            "DELETE FROM allshadow WHERE v = 'b';",
        ])
        defer { fixture.discard() }
        let query = #"SELECT "rowid", "_rowid_", "oid", v FROM allshadow ORDER BY v"#
        let expected: [[RowidCell]] = [
            [.text("r1"), .text("s1"), .text("o1"), .text("a")],
            [.text("r3"), .text("s3"), .text("o3"), .text("c")],
        ]
        let source = try fixture.sourceRows(query)
        let copy = try fixture.copyRows(query)
        let count = try fixture.copyRows("SELECT count(*) FROM allshadow")
        #expect(source == expected, "premise: the setup leaves two rows")
        #expect(copy == expected)
        #expect(count == [[.int(2)]])
    }

    /// Vector 10. The source has been ANALYZEd, so `sqlite_stat1` exists. The
    /// export must succeed, and the statistics must reach the copy as the source
    /// holds them: the pass skips every `sqlite_` table, so it never rewrites
    /// them. The user table's rows must also match.
    @Test func v10_analyzedSourceExportsAndStatRowsAreUntouched() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE analyzed(k INTEGER, v TEXT);",
            "CREATE INDEX analyzed_k ON analyzed(k);",
            "INSERT INTO analyzed(k, v) VALUES (1,'a'),(2,'b'),(3,'c'),(4,'d');",
            "ANALYZE;",
        ])
        defer { fixture.discard() }
        let stat = "SELECT tbl, idx, stat FROM sqlite_stat1 ORDER BY tbl, idx"
        let sourceStat = try fixture.sourceRows(stat)
        let copyStat = try fixture.copyRows(stat)
        let copyRows = try fixture.copyRows("SELECT k, v FROM analyzed ORDER BY k")
        #expect(!sourceStat.isEmpty, "premise: ANALYZE wrote sqlite_stat1")
        #expect(copyStat == sourceStat)
        #expect(copyRows == [
            [.int(1), .text("a")],
            [.int(2), .text("b")],
            [.int(3), .text("c")],
            [.int(4), .text("d")],
        ])
    }
}
