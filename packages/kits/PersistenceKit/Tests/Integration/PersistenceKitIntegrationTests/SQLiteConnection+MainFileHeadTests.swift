import Foundation
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

@Suite("SQLiteConnection mainFileHead", .persistenceScratchDirectory)
struct SQLiteConnectionMainFileHeadTests {
    @Test(arguments: [16, 32])
    func readsFileSizeAndFirstSixteenBytes(length: Int) throws {
        let url = PersistenceScratchDirectory.url("full-\(length).sqlite")
        let bytes: [UInt8] = Array(0..<32)
        try Data(bytes.prefix(length)).write(to: url)

        var opened: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &opened, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close_v2(opened) }
        #expect(rc == SQLITE_OK)
        let handle = try #require(opened)
        let result = try #require(SQLiteConnection.mainFileHead(of: handle))
        #expect(result.size == Int64(length))
        #expect(result.head == Array(bytes.prefix(16)))
    }

    @Test(arguments: [0] + Array(2...15))
    func shortFileHasEmptyHead(length: Int) throws {
        let url = PersistenceScratchDirectory.url("short-\(length).sqlite")
        try Data(repeating: 0x53, count: length).write(to: url)

        var opened: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &opened, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close_v2(opened) }
        #expect(rc == SQLITE_OK)
        let handle = try #require(opened)
        let result = try #require(SQLiteConnection.mainFileHead(of: handle))
        #expect(result.size == Int64(length))
        #expect(result.head == [])
    }

    @Test func oneByteFileReportsSizeZero() throws {
        let url = PersistenceScratchDirectory.url("one-byte.sqlite")
        try Data([0x53]).write(to: url)

        var opened: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &opened, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close_v2(opened) }
        #expect(rc == SQLITE_OK)
        let handle = try #require(opened)
        let result = try #require(SQLiteConnection.mainFileHead(of: handle))
        // SQLite's unixFileSize reports a 1-byte file as size 0 (ticket #3260).
        #expect(result.size == 0)
        #expect(result.head == [])
    }

    @Test func failedOpenHasNoMainFile() throws {
        let url = PersistenceScratchDirectory.url("absent.sqlite")
        var opened: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &opened, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close_v2(opened) }
        #expect(rc == SQLITE_CANTOPEN)
        let handle = try #require(opened)
        #expect(SQLiteConnection.mainFileHead(of: handle)?.size == nil)
    }

    @Test func readsOriginalFileAfterPathReplacement() throws {
        let url = PersistenceScratchDirectory.url("replaced.sqlite")
        let original: [UInt8] = Array(0..<32)
        try Data(original).write(to: url)

        var opened: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &opened, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close_v2(opened) }
        #expect(rc == SQLITE_OK)
        let handle = try #require(opened)
        try FileManager.default.removeItem(at: url)
        try Data(repeating: 0xA5, count: 48).write(to: url)

        let result = try #require(SQLiteConnection.mainFileHead(of: handle))
        #expect(result.size == 32)
        #expect(result.head == Array(original.prefix(16)))
    }
}
