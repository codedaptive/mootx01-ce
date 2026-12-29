import Foundation
import PersistenceKit
import Testing
@testable import GeniusLocusKit
@testable import aria_mcp

extension EstateFormatStampCheckTests {
    @Test(arguments: [
        (name: "live", frozen: false, setupSQL: nil, header: 2),
        (name: "frozen checkpointed WAL", frozen: true, setupSQL: nil, header: 2),
        (name: "frozen WAL with committed frames", frozen: true, setupSQL: """
            INSERT INTO glk_estate_format (id, major, minor, updated_at)
            SELECT 'wal-frame', major, minor, updated_at FROM glk_estate_format;
            """, header: 2),
        (name: "frozen rollback journal", frozen: true, setupSQL: "PRAGMA journal_mode=DELETE;", header: 1),
    ] as [(name: String, frozen: Bool, setupSQL: String?, header: UInt8)])
    func checkedStorageHonorsFrozenActivation(
        name: String, frozen: Bool, setupSQL: String?, header: UInt8
    ) async throws {
        let directory = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = try await Self.makeEstate(in: directory, stamp: .current)
        let walPath = url.path + "-wal"
        let journalPath = url.path + "-journal"
        if let setupSQL {
            try Self.executeKeepingWAL(setupSQL, at: url)
        }
        try FileManager.default.setAttributes([.posixPermissions: 0o644], ofItemAtPath: url.path)
        let before = try Self.snapshot(in: directory)
        try #require(before.main.count >= 20)
        try #require(Array(before.main[18...19]) == [header, header], "\(name) fixture header")
        if header == 1 {
            try #require(!FileManager.default.fileExists(atPath: walPath), "\(name) fixture must have no -wal")
            try #require(!FileManager.default.fileExists(atPath: journalPath), "\(name) fixture must have no -journal")
        } else if setupSQL != nil {
            try #require(before.wal.count > 0, "\(name) fixture must retain committed frames")
        }

        let checked = try await AriaMCPMain.checkedSQLiteStorage(
            databaseURL: url, encryption: .plaintext, frozen: frozen)
        #expect(checked.newDatabase == nil)
        do {
            _ = try await checked.storage.rowStore.insert(
                table: "glk_estate_format",
                values: [
                    "id": .text("activation-test"),
                    "major": .int(1),
                    "minor": .int(0),
                    "updated_at": .timestamp(Date(timeIntervalSince1970: 0)),
                ])
            #expect(!frozen, "frozen storage must refuse writes")
        } catch StorageError.backendError(let text) where frozen {
            #expect(text.contains("frozen storage refuses writes"))
        }
        await checked.storage.close()

        let attributes = try FileManager.default.attributesOfItem(atPath: url.path)
        let mode = try #require(attributes[.posixPermissions] as? NSNumber).intValue
        #expect(mode == (frozen ? 0o644 : 0o600))
        if frozen {
            let after = try Self.snapshot(in: directory)
            #expect(after == before, "\(name): \(Self.changeMessage(before: before, after: after))")
            #expect(Array(after.main.dropFirst(18).prefix(2)) == [header, header], "\(name) header bytes 18-19")
            if header == 1 {
                #expect(!FileManager.default.fileExists(atPath: walPath), "\(name) must gain no -wal")
                #expect(!FileManager.default.fileExists(atPath: journalPath), "\(name) must gain no -journal")
            }
        }
    }
}
