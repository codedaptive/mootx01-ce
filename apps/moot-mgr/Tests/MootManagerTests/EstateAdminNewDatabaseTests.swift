// EstateAdminNewDatabaseTests.swift
//
// SQLite new-database token identity and refusals before storage is built.
//
// Names (R-14): the Rust twins are the three tests of the same names in
// rust/tests/integration/estate_admin_new_database_tests.rs (integration group).

import Testing
import Foundation
import GeniusLocusKit
@testable import MootManager
@testable import MootManagerTestSupport

@Suite("EstateAdmin — new SQLite databases")
struct EstateAdminNewDatabaseTests {
    @Test func existingSQLiteFileIsRefusedBeforeStorageIsBuilt() async throws {
        let dir = adminScratchEstatesDir()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let admin = makeTestAdmin(
            estatesDirectory: dir,
            postureSource: .encrypted,
            keychainService: testEstateKeyService(for: dir))
        let id = UUID()
        let url = dir.appendingPathComponent("\(id.uuidString).sqlite", isDirectory: false)
        var bytes = Data("SQLite format 3\0".utf8)
        bytes.append(Data(repeating: 0, count: 4096 - bytes.count))
        try bytes.write(to: url)

        do {
            _ = try await admin.makeStorage(backend: .sqlite, estateID: id)
            Issue.record("An existing database must be refused")
        } catch let refusal as SourceDatabaseRefusal {
            #expect(refusal == SourceDatabaseRefusal(
                reason: "source database is not new: \(url.path) already holds a database"))
        } catch {
            Issue.record("Expected SourceDatabaseRefusal, got \(error)")
        }

        #expect(try Data(contentsOf: url) == bytes)
        for suffix in ["-wal", "-shm", "-journal"] {
            #expect(!FileManager.default.fileExists(atPath: url.path + suffix))
        }
        #expect(try Set(FileManager.default.contentsOfDirectory(atPath: dir.path)) == [url.lastPathComponent])
    }

    @Test func directoryAtTheEstatePathIsRefusedAsUnclassified() async throws {
        let dir = adminScratchEstatesDir()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let admin = makeTestAdmin(
            estatesDirectory: dir,
            postureSource: .encrypted,
            keychainService: testEstateKeyService(for: dir))
        let id = UUID()
        let url = dir.appendingPathComponent("\(id.uuidString).sqlite", isDirectory: false)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: false)

        do {
            _ = try await admin.makeStorage(backend: .sqlite, estateID: id)
            Issue.record("A directory at the database path must be refused")
        } catch let refusal as SourceDatabaseRefusal {
            #expect(refusal.reason.hasPrefix("source database could not be classified: "))
            #expect(refusal.reason.contains("is a directory"))
        } catch {
            Issue.record("Expected SourceDatabaseRefusal, got \(error)")
        }

        var isDirectory: ObjCBool = false
        #expect(FileManager.default.fileExists(atPath: url.path, isDirectory: &isDirectory))
        #expect(isDirectory.boolValue)
    }

    @Test func freshSQLitePathMintsATokenForThatPath() throws {
        let dir = adminScratchEstatesDir()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("first.sqlite", isDirectory: false)
        let sibling = dir.appendingPathComponent("second.sqlite", isDirectory: false)

        let token = try EstateAdmin.newSQLiteDatabase(at: path)
        let expected = try #require(try EstateDatabaseClassifier.sqliteFile(at: path))
        let other = try #require(try EstateDatabaseClassifier.sqliteFile(at: sibling))

        #expect(token == expected)
        #expect(token != other)
        #expect(!FileManager.default.fileExists(atPath: path.path))
    }
}
