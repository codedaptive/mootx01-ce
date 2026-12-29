// Adoption refuses historical audit layouts without a storage layout ledger
// and zero-length estates with a pre-encryption aside.
#if os(macOS)
import Foundation
import GeniusLocusKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import mootx01

private final class AdoptionMoves: @unchecked Sendable {
    private let lock = NSLock()
    private var paths: [URL] = []
    func record(_ url: URL) { lock.withLock { paths.append(url) } }
    var value: [URL] { lock.withLock { paths } }
}

@Suite("Reused estate adoption", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct ReusedEstateAdoptionTests {
    private let estateID = UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
    private let rowID = UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!
    private let firstID = UUID(uuidString: "CCCCCCCC-CCCC-CCCC-CCCC-CCCCCCCCCCCC")!
    private let secondID = UUID(uuidString: "DDDDDDDD-DDDD-DDDD-DDDD-DDDDDDDDDDDD")!

    private func manager(in scratch: MultiEstateMountScratch) throws -> (URL, URL) {
        let config = scratch.root.appendingPathComponent("config", isDirectory: true)
        let manager = config.appendingPathComponent("moot-mgr", isDirectory: true)
        try FileManager.default.createDirectory(at: manager, withIntermediateDirectories: true)
        try Data("history".utf8).write(to: manager.appendingPathComponent("history"))
        return (config, manager)
    }

    // Match ordinary open's WAL mode so journal setup cannot change the bytes under test.
    private func legacy(_ url: URL, qid: Bool) throws {
        var db: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil) == SQLITE_OK)
        defer { sqlite3_close(db) }
        let sql = """
            PRAGMA journal_mode=WAL;
            CREATE TABLE "_storagekit_audit" (
              "event_id" TEXT NOT NULL, "hlc" INTEGER NOT NULL,
              "physical_time" INTEGER NOT NULL, "logical_count" INTEGER NOT NULL, "node_id" INTEGER NOT NULL,
              "estate_uuid" TEXT NOT NULL, "row_id" TEXT NOT NULL, "verb" TEXT NOT NULL,
              "before_adjective" INTEGER, "before_operational" INTEGER, "before_provenance" INTEGER,
              "after_adjective" INTEGER NOT NULL, "after_operational" INTEGER NOT NULL,
              "after_provenance" INTEGER NOT NULL, "before_lattice_anchor" INTEGER,
              "after_lattice_anchor" INTEGER NOT NULL,
              \(qid ? "\"before_lattice_qid\" INTEGER, \"after_lattice_qid\" INTEGER NOT NULL DEFAULT 0," : "")
              "actor" TEXT NOT NULL, \(qid ? "\"reason\" TEXT," : "")
              PRIMARY KEY ("event_id", "hlc")
            );
            CREATE INDEX "_storagekit_audit_row_hlc" ON "_storagekit_audit" ("row_id", "hlc");
            INSERT INTO "_storagekit_audit" (event_id, hlc, physical_time, logical_count, node_id,
              estate_uuid, row_id, verb, before_adjective, before_operational, before_provenance,
              after_adjective, after_operational, after_provenance, before_lattice_anchor, after_lattice_anchor,
              actor \(qid ? ", reason, before_lattice_qid, after_lattice_qid" : ""))
            VALUES
              ('\(firstID.uuidString)', (1 << 56) | (1 << 40) | 100, 100, 1, 1,
               '\(estateID.uuidString)', '\(rowID.uuidString)', 'create', NULL, NULL, NULL,
               11, 12, 13, NULL, 14, 'alice' \(qid ? ", 'first reason', NULL, 15" : "")),
              ('\(secondID.uuidString)', (2 << 56) | (2 << 40) | 200, 200, 2, 2,
               '\(estateID.uuidString)', '\(rowID.uuidString)', 'update', 21, 22, 23,
               24, 25, 26, 27, 28, 'bob' \(qid ? ", NULL, 29, 30" : ""));
            """
        try #require(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
    }

    private func swiftAudit(_ url: URL) throws {
        var db: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil) == SQLITE_OK)
        defer { sqlite3_close(db) }
        // SQLiteSchema.auditTableSQL at ff6fad83c9.
        let sql = """
            PRAGMA journal_mode=WAL;
            CREATE TABLE "_storagekit_audit" (
              "event_id" TEXT NOT NULL, "hlc" INTEGER NOT NULL,
              "estate_uuid" TEXT NOT NULL, "row_id" TEXT NOT NULL, "verb" TEXT NOT NULL,
              "before_adj" INTEGER, "before_op" INTEGER, "before_pv" INTEGER,
              "after_adj" INTEGER NOT NULL, "after_op" INTEGER NOT NULL, "after_pv" INTEGER NOT NULL,
              "before_udc" INTEGER, "before_qid" INTEGER,
              "after_udc" INTEGER NOT NULL, "after_qid" INTEGER NOT NULL,
              "actor" TEXT NOT NULL, "reason" TEXT,
              "physical_time" INTEGER NOT NULL DEFAULT 0, "logical_count" INTEGER NOT NULL DEFAULT 0,
              "node_id" INTEGER NOT NULL DEFAULT 0, PRIMARY KEY ("event_id", "hlc")
            );
            CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit"
              ("row_id", "physical_time", "logical_count", "node_id");
            CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit"
              ("physical_time", "logical_count", "node_id");
            INSERT INTO "_storagekit_audit" (event_id, hlc, physical_time, logical_count, node_id,
              estate_uuid, row_id, verb, before_adj, before_op, before_pv,
              after_adj, after_op, after_pv, before_udc, after_udc,
              actor, reason, before_qid, after_qid)
            VALUES
              ('\(firstID.uuidString)', (1 << 56) | (1 << 40) | 100, 100, 1, 1,
               '\(estateID.uuidString)', '\(rowID.uuidString)', 'create', NULL, NULL, NULL,
               11, 12, 13, NULL, 14, 'alice', 'first reason', NULL, 15),
              ('\(secondID.uuidString)', (2 << 56) | (2 << 40) | 200, 200, 2, 2,
               '\(estateID.uuidString)', '\(rowID.uuidString)', 'update', 21, 22, 23,
               24, 25, 26, 27, 28, 'bob', NULL, 29, 30);
            """
        try #require(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
    }

    // An audit table without a layout ledger reads as layout 0. Only upgrade may migrate it.
    // PERSISTENCEKIT_SPEC.md:730-737; PERSISTENCEKIT_INTERFACE.md:4896.
    @Test("refuses 7a155e2fa3, 1eac1ab6d464 and ff6fad83c9 layouts until mootx01 upgrade",
          arguments: ["7a155e2fa3", "1eac1ab6d464", "ff6fad83c9"])
    func refusesHistoricalLayoutsUntilUpgrade(layout: String) async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let (config, manager) = try manager(in: scratch)
        try scratch.activate("beta")
        var catalog = try scratch.load()
        let record = try #require(catalog.record(named: "alpha"))
        if layout == "ff6fad83c9" {
            try swiftAudit(record.databaseURL)
        } else {
            try legacy(record.databaseURL, qid: layout != "7a155e2fa3")
        }
        let before = try Data(contentsOf: record.databaseURL)
        let moves = AdoptionMoves()
        var failure: (any Error)?
        do {
            try await ReusedEstateAdoption.adopt(record: record, catalog: &catalog,
                                                configurationDirectory: config, using: moves.record)
        } catch { failure = error }
        let error = try #require(failure)
        #expect(String(describing: error) == "cannot upgrade reused estate \(record.databaseURL.path): storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade")
        #expect(try Data(contentsOf: record.databaseURL) == before)
        #expect(moves.value.isEmpty)
        #expect(try Data(contentsOf: manager.appendingPathComponent("history")) == Data("history".utf8))
        #expect(catalog.active.name == "beta")
        #expect(try scratch.load().active.name == "beta")
    }

    @Test("zero-length estate with pre-encryption aside is refused")
    func emptyEstateWithOrphanIsRefused() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let (config, manager) = try manager(in: scratch)
        try scratch.activate("beta")
        let record = try #require(try scratch.load().record(named: "alpha"))
        let aside = URL(fileURLWithPath: record.databaseURL.path + ".pre-encryption")
        try Data().write(to: record.databaseURL)
        try Data("estate".utf8).write(to: aside)
        var catalog = try scratch.load()
        let moves = AdoptionMoves()
        var failure: (any Error)?
        do {
            try await ReusedEstateAdoption.adopt(record: record, catalog: &catalog,
                                                configurationDirectory: config, using: moves.record)
        } catch { failure = error }
        let error = try #require(failure)
        let guardError = EstateOpenPosture.Error.preEncryptionOrphan(databaseURL: record.databaseURL, recovery: aside.path)
        #expect(String(describing: error) == "cannot inspect reused estate \(record.databaseURL.path): \(guardError)")
        #expect(try Data(contentsOf: aside) == Data("estate".utf8))
        #expect(try Data(contentsOf: record.databaseURL).isEmpty)
        #expect(moves.value.isEmpty)
        #expect(try Data(contentsOf: manager.appendingPathComponent("history")) == Data("history".utf8))
        #expect(try scratch.load().active.name == "beta")
    }
}
#endif
