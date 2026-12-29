import Testing
import Foundation
import PersistenceKit
import GeniusLocusKit
@testable import aria_mcp

extension EstateFormatStampCheckTests {
    @Test func absentDatabaseFileIsNotCheckedAndIsCreated() async throws {
        let directory = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        #expect(!FileManager.default.fileExists(atPath: url.path))
        let expected = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))

        let checked = try await AriaMCPMain.checkedSQLiteStorage(databaseURL: url, encryption: .plaintext, frozen: false)
        await checked.storage.close()
        #expect(checked.newDatabase == expected)
        #expect(FileManager.default.fileExists(atPath: url.path),
                "storage must create the estate file when it is absent")
    }

    @Test func zeroLengthDatabaseFileIsNotCheckedAsAnEstate() async throws {
        let directory = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        try #require(FileManager.default.createFile(atPath: url.path, contents: Data()))
        #expect(try Self.bytes(at: url).isEmpty)
        let expected = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))

        let checked = try await AriaMCPMain.checkedSQLiteStorage(databaseURL: url, encryption: .plaintext, frozen: false)
        await checked.storage.close()
        #expect(checked.newDatabase == expected)
    }

    @Test func absentParentDirectoryIsCreatedBeforeMintingToken() async throws {
        let directory = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let parent = directory.appendingPathComponent("nested/estate", isDirectory: true)
        let url = parent.appendingPathComponent("estate.sqlite")
        #expect(!FileManager.default.fileExists(atPath: parent.path))

        let checked = try await AriaMCPMain.checkedSQLiteStorage(databaseURL: url, encryption: .plaintext, frozen: false)
        await checked.storage.close()
        #expect(checked.newDatabase != nil)
        var isDirectory: ObjCBool = false
        #expect(FileManager.default.fileExists(atPath: parent.path, isDirectory: &isDirectory))
        #expect(isDirectory.boolValue)
    }

    @Test func directoryAtDatabasePathThrowsSQLitePathError() async throws {
        let directory = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite", isDirectory: true)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: false)

        do {
            let checked = try await AriaMCPMain.checkedSQLiteStorage(databaseURL: url, encryption: .plaintext, frozen: false)
            await checked.storage.close()
            Issue.record("a directory at the database path must be refused")
        } catch {
            #expect(!(error is EstateFormatError))
            #expect(error is AriaMCPMain.SQLitePathError)
        }
    }
}
