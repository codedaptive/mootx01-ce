#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

@Suite("removeInstallKeyBackup")
struct RemoveInstallKeyBackupTests {
    @Test("removes this directory's record and temps, keeps a foreign record, leaves the key directory",
          arguments: [nil, "/some/other/estates"] as [String?])
    func removesOnlyItsOwnRecord(foreignPath: String?) throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let key = Data(repeating: 0xA7, count: 32)
        try scratch.writeRecord(key, forPath: foreignPath)
        let recordName = scratch.recordURL.lastPathComponent
        try Data("partial".utf8).write(
            to: scratch.backupFolder.appendingPathComponent(".\(recordName).0123456789abcdef.tmp"))
        let estate = scratch.keyDir.appendingPathComponent("estate.sqlite")
        try Data("the key file".utf8).write(to: scratch.keyURL)
        try Data("an estate".utf8).write(to: estate)

        try Migrator.removeInstallKeyBackup(inDirectory: scratch.keyDir, backup: scratch.backup)

        let left = try FileManager.default.contentsOfDirectory(atPath: scratch.backupFolder.path)
        #expect(left == (foreignPath == nil ? [] : [recordName]))
        if let foreignPath {
            #expect(try Data(contentsOf: scratch.recordURL) == key + Data(foreignPath.utf8))
        }
        #expect(try Data(contentsOf: scratch.keyURL) == Data("the key file".utf8))
        #expect(try Data(contentsOf: estate) == Data("an estate".utf8))
    }

    @Test("an absent record and backup folder succeed and create nothing")
    func absentCreatesNothing() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try Migrator.removeInstallKeyBackup(inDirectory: scratch.keyDir, backup: scratch.backup)
        #expect(!entryExists(scratch.backupFolder))
        #expect(!entryExists(scratch.keyURL))
    }
}

#endif
