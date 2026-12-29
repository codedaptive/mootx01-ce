// ExportRowidTests+Triggers.swift
//
// Vector 6 of the export's ROWID PASS: the copied triggers must not fire on the pass's own
// DELETE and INSERT, so the copy's trigger log equals the source's, and the tripwire that
// compares the two logs is itself checked (vector 6b). Default lane.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// Vector 6's source: a keyless table `trg` and a log table `trglog`, with an
/// AFTER INSERT and an AFTER DELETE trigger on `trg` that write the log. The
/// setup inserts four rows and deletes rowid 2, so the log holds five rows.
private let triggerSetup: [String] = [
    "CREATE TABLE trg(v TEXT);",
    "CREATE TABLE trglog(id INTEGER PRIMARY KEY, note TEXT);",
    "CREATE TRIGGER trg_ai AFTER INSERT ON trg BEGIN INSERT INTO trglog(note) VALUES ('ins:' || NEW.v); END;",
    "CREATE TRIGGER trg_ad AFTER DELETE ON trg BEGIN INSERT INTO trglog(note) VALUES ('del:' || OLD.v); END;",
    "INSERT INTO trg(v) VALUES ('a'),('b'),('c'),('d');",
    "DELETE FROM trg WHERE rowid = 2;",
]

/// The trigger log in id order. Read from the source and from the copy alike.
private let triggerLogQuery = "SELECT id, note FROM trglog ORDER BY id"

/// The trigger tripwire. Returns nil when the copy's trigger log equals the
/// source's, in id order. Otherwise it returns a description of both logs. The
/// normal vector requires nil. The broken-precondition vector requires a
/// description, so a comparison that stopped seeing the difference would fail it.
private func triggerLogMismatch(_ fixture: RowidExport) throws -> String? {
    let source = try fixture.sourceRows(triggerLogQuery)
    let copy = try fixture.copyRows(triggerLogQuery)
    guard copy != source else { return nil }
    return "the copy's trglog \(copy) differs from the source's \(source)"
}

/// The ROWID PASS's DELETE and INSERT on `trg`, run from a connection that has
/// the copy attached with its schema loaded, so the copy's triggers are live.
/// The pass avoids this state by running before DETACH, on a connection that
/// has not loaded the copy's schema. The source is `main`, so the INSERT reads
/// the source's rows.
private func rewriteTriggerTableWithItsTriggersLive(_ fixture: RowidExport) throws {
    let db = try Migrator.openRaw(path: fixture.source.path)
    defer { sqlite3_close_v2(db) }
    let keyLiteral = try Migrator.rawKeyLiteral(forKeyHex: Migrator.keyHex(rowidTestKey))
    try Migrator.exec(
        db,
        sql: "ATTACH \(Migrator.sqlQuoted(fixture.copy.path)) AS encrypted KEY \(keyLiteral);",
        step: "attach")
    // Reading the attached schema loads it, and the triggers load with it.
    let triggers = try rowidRows(
        db, "SELECT count(*) FROM encrypted.sqlite_master WHERE type = 'trigger';")
    #expect(triggers == [[.int(2)]], "premise: the copy's two triggers are loaded on this connection")
    try Migrator.exec(db, sql: "DELETE FROM encrypted.trg;", step: "rewrite")
    try Migrator.exec(
        db,
        sql: "INSERT INTO encrypted.trg(rowid, v) SELECT rowid, v FROM main.trg ORDER BY rowid;",
        step: "rewrite")
}

extension ExportRowidTests {
    /// Vector 6, the trigger log. The copied triggers must not fire on the
    /// pass's own DELETE and INSERT, or the log gains rows the source never had.
    /// The source log is five rows: four inserts and one delete. The pass runs
    /// before DETACH, on a connection that has not loaded the copy's schema, so
    /// the copied triggers do not fire. Vector 6b breaks that precondition on
    /// purpose to show that this comparison catches it.
    @Test func v06_triggerLogRowsEqualTheSource() throws {
        let fixture = try RowidExport.make(setup: triggerSetup)
        defer { fixture.discard() }
        let expectedLog: [[RowidCell]] = [
            [.int(1), .text("ins:a")],
            [.int(2), .text("ins:b")],
            [.int(3), .text("ins:c")],
            [.int(4), .text("ins:d")],
            [.int(5), .text("del:b")],
        ]
        let source = try fixture.sourceRows(triggerLogQuery)
        #expect(source == expectedLog, "premise: the source log holds the five rows the setup writes")
        let mismatch = try triggerLogMismatch(fixture)
        #expect(mismatch == nil, "\(mismatch ?? "")")
    }

    /// Vector 6, the trigger-bearing table's rowids. The copied triggers do not
    /// change the rowid result: the copy keeps rowids 1, 3 and 4.
    @Test func v06_keylessTableWithTriggersKeepsItsRowids() throws {
        let fixture = try RowidExport.make(setup: triggerSetup)
        defer { fixture.discard() }
        let copy = try fixture.copyRows("SELECT _rowid_, v FROM trg ORDER BY _rowid_")
        #expect(copy == [
            [.int(1), .text("a")],
            [.int(3), .text("c")],
            [.int(4), .text("d")],
        ])
    }

    /// Vector 6b, the tripwire's precondition broken on purpose. The same
    /// rewrite that the pass runs on `trg` is run here on a connection where the
    /// copy's triggers are loaded. The copy's log gains six rows: three delete
    /// logs and three insert logs, so it holds eleven. The comparison that
    /// vector 6 relies on must report that difference. If it did not, vector 6
    /// could not catch the hazard the pass's ordering avoids.
    @Test func v06b_triggerTripwireFailsWhenTheCopySchemaIsAlreadyLoaded() throws {
        let fixture = try RowidExport.make(setup: triggerSetup)
        defer { fixture.discard() }
        let before = try triggerLogMismatch(fixture)
        #expect(before == nil, "premise: the untouched copy passes the tripwire: \(before ?? "")")
        try rewriteTriggerTableWithItsTriggersLive(fixture)
        let after = try triggerLogMismatch(fixture)
        #expect(after != nil, "the tripwire must report the log rows the live triggers wrote")
        let count = try fixture.copyRows("SELECT count(*) FROM trglog;")
        #expect(count == [[.int(11)]], "five copied rows, three delete logs, three insert logs: \(count)")
    }
}
