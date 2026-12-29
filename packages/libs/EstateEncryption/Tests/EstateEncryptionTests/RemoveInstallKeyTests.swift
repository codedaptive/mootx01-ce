// RemoveInstallKeyTests.swift
//
// removeInstallKey (R-33): the key file and its record go, and the refusals that
// leave both in place. The staging-temp sweep is in RemoveInstallKeyTests+StagingTemps.swift,
// and the R-45 directory-in-use refusals in RemoveInstallKeyTests+DirectoryInUse.swift.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]RemoveInstallKeyTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).
// Record-content path /some/other/estates is a value only.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("removeInstallKey (R-33)")
struct RemoveInstallKeyTests {
    /// Key and record both go, and the same directory then takes a NEW key
    /// with no installKeyBackupMismatch (the regression R-39 guards).
    @Test("removes the key then its record; a new key follows cleanly")
    func removesBothThenNewKey() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let old = try Migrator.createInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        #expect(entryExists(scratch.recordURL), "test premise")
        try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        #expect(!entryExists(scratch.keyURL))
        #expect(!entryExists(scratch.recordURL))
        let fresh = try Migrator.createInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        #expect(fresh != old)
        let loaded = try Migrator.loadInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        #expect(loaded == Migrator.LoadedInstallKey(key: fresh, source: .keyFile))
    }

    @Test("nothing present: succeeds and creates nothing")
    func nothingPresent() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        #expect(!entryExists(scratch.backupFolder), "a removal creates no backup folder")
        #expect(!entryExists(scratch.keyURL))
    }

    @Test("a wrong-length key file is still removed, with the record")
    func wrongLengthKeyRemoved() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try scratch.writeRecord(randomKey())
        try Data("short".utf8).write(to: scratch.keyURL)
        try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        #expect(!entryExists(scratch.keyURL))
        #expect(!entryExists(scratch.recordURL))
    }

    @Test("a link at the key path is refused and nothing is removed")
    func linkRefused() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try scratch.writeRecord(randomKey())
        let target = try KeyPathOccupant.linkToFile.plant(in: scratch)
        #expect(throws: MigrationError.installKeyPathOccupied(
            path: scratch.keyURL.path, kind: "symbolic link")) {
            try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        }
        try KeyPathOccupant.linkToFile.assertIntact(in: scratch, target: target)
        #expect(entryExists(scratch.recordURL))
    }

    @Test("another directory's record is left byte for byte; the key file goes")
    func foreignRecordLeft() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try randomKey().write(to: scratch.keyURL)
        let otherKey = randomKey()
        try scratch.writeRecord(otherKey, forPath: "/some/other/estates")
        let before = try Data(contentsOf: scratch.recordURL)
        try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        #expect(!entryExists(scratch.keyURL))
        #expect(try Data(contentsOf: scratch.recordURL) == before)
    }

    @Test("a record shorter than a key stops the removal; nothing is removed")
    func unconfirmableRecordRefused() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let key = randomKey()
        try key.write(to: scratch.keyURL)
        try FileManager.default.createDirectory(at: scratch.backupFolder, withIntermediateDirectories: false)
        #expect(chmod(scratch.backupFolder.path, 0o700) == 0)
        try Data("0123".utf8).write(to: scratch.recordURL)
        #expect(throws: MigrationError.installKeyUnavailable(
            path: scratch.recordURL.path,
            detail: "the backup record is 4 bytes, shorter than a key")) {
            try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        }
        #expect(try Data(contentsOf: scratch.keyURL) == key)
        #expect(try Data(contentsOf: scratch.recordURL) == Data("0123".utf8))
    }

    @Test("a backup folder others can reach stops the removal; nothing is removed")
    func openFolderRefused() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        #expect(chmod(scratch.backupFolder.path, 0o755) == 0)
        do {
            try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
            Issue.record("an open backup folder must stop the removal")
        } catch let MigrationError.installKeyUnavailable(_, detail) {
            #expect(detail.contains("mode 755"), "\(detail)")
        }
        #expect(try Data(contentsOf: scratch.keyURL) == key)
        #expect(entryExists(scratch.recordURL))
    }
}

#endif
