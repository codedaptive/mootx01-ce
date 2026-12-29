// DoubleQuotedStringsOffProbeFixtures.swift
// DoubleQuotedStringsOffTests setup: the DQS readback and the DML and DDL probes.

import Testing
import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension DoubleQuotedStringsOffTests {

    // MARK: - Probes

    /// Reads back both DQS flags and probes an unknown double-quoted name: one
    /// as a column read (DML), one as a CHECK constraint (DDL). The control read
    /// shows the connection works, so a refusal means DQS.
    func expectDoubleQuotedStringsOff(_ connection: SQLiteConnection, path: String) {
        var dml: Int32 = -1
        var ddl: Int32 = -1
        let rc = persistencekit_sqlite_read_dqs(connection.handle, &dml, &ddl)
        #expect(rc == SQLITE_OK, "\(path): DQS readback failed with rc=\(rc)")
        #expect(dml == 0, "\(path): SQLITE_DBCONFIG_DQS_DML must be off; got \(dml)")
        #expect(ddl == 0, "\(path): SQLITE_DBCONFIG_DQS_DDL must be off; got \(ddl)")
        #expect(firstText(connection, "SELECT 'ok'") == "ok",
                "\(path): the control read failed, so the probes below prove nothing")
        #expect(firstText(connection, "SELECT \"pk_dqs_probe\"").contains("no such column"),
                "\(path): DML must refuse a double-quoted unknown name as a column")
        #expect(ddlProbe(connection).contains("no such column"),
                "\(path): DDL must refuse a double-quoted unknown name in a CHECK constraint")
    }

    /// The first text value of `sql`, or `refused: <error>` when SQLite raises
    /// instead. The probes read the error text as the answer.
    private func firstText(_ connection: SQLiteConnection, _ sql: String) -> String {
        do {
            let stmt = try connection.prepare(sql)
            defer { stmt.finalize() }
            guard try stmt.step() else { return "no row" }
            return stmt.columnText(0) ?? "NULL"
        } catch {
            return "refused: \(error)"
        }
    }

    /// Creates a temporary table whose CHECK constraint names an unknown
    /// double-quoted column. With DQS on, SQLite accepts it and reads the name as a
    /// string. With DDL DQS off, creation fails with "no such column". A DEFAULT
    /// clause cannot serve as this probe: the grammar reads a bare `DEFAULT "name"`
    /// as a string whatever the DDL setting.
    private func ddlProbe(_ connection: SQLiteConnection) -> String {
        defer { try? connection.exec("DROP TABLE IF EXISTS temp.pk_dqs_probe") }
        do {
            try connection.exec("CREATE TEMP TABLE pk_dqs_probe (x TEXT CHECK (x = \"pk_dqs_probe\"))")
            return "accepted"
        } catch {
            return "refused: \(error)"
        }
    }
}
