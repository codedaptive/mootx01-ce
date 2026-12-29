#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("moveInstallKeyBackup")
struct MoveInstallKeyBackupTests {
    static let key = Data(repeating: 0xA7, count: 32)
    private static let foreignPath = "/some/other/estates"

    @Test("only to's record is left, whether or not to already held the same key",
          arguments: [false, true])
    func movesTheRecord(toHoldsSameKey: Bool) throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try plantFrom(scratch)
        try Data("not a key".utf8).write(to: scratch.keyURL)
        let to = toDirectory(scratch)
        let expected = Self.key + Data(to.path.utf8)
        if toHoldsSameKey { try expected.write(to: toRecordURL(scratch)) }

        try Migrator.moveInstallKeyBackup(
            fromDirectory: scratch.keyDir, toDirectory: URL(fileURLWithPath: to.path + "/."),
            backup: scratch.backup)

        #expect(try backupContents(scratch) == [toRecordURL(scratch).lastPathComponent: expected])
        #expect(try Data(contentsOf: scratch.keyURL) == Data("not a key".utf8))
        #expect(!entryExists(to))
    }

    @Test("a refusal changes nothing in the backup folder", arguments: MoveRefusal.allCases)
    func refusalChangesNothing(_ refusal: MoveRefusal) throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let to = toDirectory(scratch)
        let toRecord = toRecordURL(scratch)
        let foreignDetail = "the backup record belongs to another directory"
        let expected: MigrationError
        switch refusal {
        case .toHoldsAnotherKey:
            try plantFrom(scratch)
            try (Data(repeating: 0x5C, count: 32) + Data(to.path.utf8)).write(to: toRecord)
            expected = .installKeyExists(path: toRecord.path)
        case .toIsForeign:
            try plantFrom(scratch)
            try (Self.key + Data(Self.foreignPath.utf8)).write(to: toRecord)
            expected = .installKeyUnavailable(path: toRecord.path, detail: foreignDetail)
        case .fromIsForeign:
            try plantFrom(scratch, forPath: Self.foreignPath)
            expected = .installKeyUnavailable(path: scratch.recordURL.path, detail: foreignDetail)
        }
        let before = try backupContents(scratch)
        #expect(throws: expected) {
            try Migrator.moveInstallKeyBackup(
                fromDirectory: scratch.keyDir, toDirectory: to, backup: scratch.backup)
        }
        #expect(try backupContents(scratch) == before)
    }

    @Test("an absent from record succeeds and writes nothing")
    func absentFromWritesNothing() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try Migrator.moveInstallKeyBackup(
            fromDirectory: scratch.keyDir, toDirectory: toDirectory(scratch), backup: scratch.backup)
        #expect(!entryExists(scratch.backupFolder))
    }

    @Test("an absent from record sweeps its staging temp")
    func absentFromSweepsItsStagingTemp() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try plantFromTemp(scratch)
        try Migrator.moveInstallKeyBackup(
            fromDirectory: scratch.keyDir, toDirectory: toDirectory(scratch), backup: scratch.backup)
        #expect(try backupContents(scratch).isEmpty)
    }

    @Test("a move onto the same directory changes nothing", arguments: ["", "/.", "/../estates"])
    func sameDirectoryChangesNothing(suffix: String) throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try plantFrom(scratch)
        let before = try backupContents(scratch)
        try Migrator.moveInstallKeyBackup(
            fromDirectory: scratch.keyDir,
            toDirectory: URL(fileURLWithPath: scratch.keyDir.path + suffix), backup: scratch.backup)
        #expect(try backupContents(scratch) == before)
    }
}

#endif
