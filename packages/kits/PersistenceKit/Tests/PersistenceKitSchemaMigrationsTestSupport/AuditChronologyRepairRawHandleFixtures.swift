import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension AuditRepairFixtures {


    static func openRawFixture(_ url: URL) throws -> OpaquePointer {
        var handle: OpaquePointer?
        let flags = SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &handle, flags, nil)
        try #require(rc == SQLITE_OK, "raw fixture open failed with \(rc)")
        return try #require(handle, "raw fixture open returned no handle")
    }

    static func disableDQS(_ handle: OpaquePointer) throws {
        try #require(persistencekit_sqlite_disable_dqs(handle) == SQLITE_OK, "turning DQS off failed")
    }

    static func dqsState(_ handle: OpaquePointer) throws -> (dml: Int32, ddl: Int32) {
        var dml: Int32 = -1
        var ddl: Int32 = -1
        let rc = persistencekit_sqlite_read_dqs(handle, &dml, &ddl)
        try #require(rc == SQLITE_OK, "reading the DQS state failed")
        return (dml, ddl)
    }

    static func rawExec(_ handle: OpaquePointer, _ sql: String) throws {
        let rc = sqlite3_exec(handle, sql, nil, nil, nil)
        try #require(rc == SQLITE_OK,
                     "fixture statement failed: \(String(cString: sqlite3_errmsg(handle))) in \(sql)")
    }
}
