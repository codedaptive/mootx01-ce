// RepairInstallKeyTests.swift
//
// repairInstallKey: put the backup's key back at db.key, or refuse and write nothing.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]RepairInstallKeyTests/"
//
// Ten tests of RepairInstallKeyTests and BackupRecordPublishTests (C2; A8, C1,
// C3, F1 V1-V6) stage, close, link and rename real files through the production
// seams, so they are in the integration group, in suites of the same names in
// Tests/Integration/EstateEncryptionIntegrationTests. Run them with the same trait
// and those two filters under GROUP=integration:
//
//   make test-one DIR=packages/libs/EstateEncryption GROUP=integration \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]BackupRecordPublishTests/ --filter [./]RepairInstallKeyTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// Checks, by lstat only, that a `.replaced` repair put a new db.key at the name:
/// a regular file at 0600 under a different inode than `before`. The inode change
/// shows the entry was published by rename, not rewritten in place. The test does
/// not observe that the file was never wider than 0600 at any moment; that holds
/// by construction (the temp is created at 0600, `fchmod` pins 0600, then rename).
private func expectPublishedReplacement(_ s: CustodyScratch, replacing before: stat) throws {
    var after = stat()
    try #require(lstat(s.keyURL.path, &after) == 0)
    #expect(after.st_mode & S_IFMT == S_IFREG)
    #expect(after.st_ino != before.st_ino)
    #expect(mode(s.keyURL) == 0o600)
}

@Suite("repairInstallKey")
struct RepairInstallKeyTests {
    @Test func repairReplacesWrongLengthKeyFile() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        try Data("seven b".utf8).write(to: s.keyURL)
        var before = stat(); try #require(lstat(s.keyURL.path, &before) == 0)
        #expect(try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup) == .replaced)
        try expectPublishedReplacement(s, replacing: before)
        #expect(try Data(contentsOf: s.keyURL) == key)
        #expect(try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
            == Migrator.LoadedInstallKey(key: key, source: .keyFile))
    }

    /// R-237: a `db.key` that cannot be read may hold a valid key that differs
    /// from the backup, and repair cannot see which. It refuses and writes nothing.
    @Test(.enabled(if: notRoot, rootReason))
    func repairRefusesUnreadableKeyFile() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        var other = key; other[0] ^= 0xff
        try other.write(to: s.keyURL)
        #expect(chmod(s.keyURL.path, 0o000) == 0)
        #expect(mode(s.keyURL) == 0o000)
        var before = stat(); try #require(lstat(s.keyURL.path, &before) == 0)

        let error = #expect(throws: MigrationError.self) {
            try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup)
        }
        guard case let .installKeyUnavailable(path, detail) = error else {
            Issue.record("expected installKeyUnavailable, got \(String(describing: error))")
            return
        }
        #expect(path == s.keyURL.path)
        #expect(detail.hasPrefix("the key file cannot be read: "))

        // Checked before the restore below, which would set 0600 on whatever is there.
        var after = stat(); try #require(lstat(s.keyURL.path, &after) == 0)
        #expect(after.st_mode & S_IFMT == S_IFREG)
        #expect(after.st_ino == before.st_ino)
        #expect(mode(s.keyURL) == 0o000)
        #expect(try entryNames(s.keyDir) == ["db.key"], "nothing was staged in the key directory")
        // Restore read permission so the contents can be read.
        #expect(chmod(s.keyURL.path, 0o600) == 0)
        #expect(try Data(contentsOf: s.keyURL) == other)
    }

    @Test func repairRefusesValidDifferingKeyFile() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        var other = key; other[0] ^= 0xff
        try other.write(to: s.keyURL)
        #expect(chmod(s.keyURL.path, 0o640) == 0)
        var before = stat(); try #require(lstat(s.keyURL.path, &before) == 0)
        #expect(throws: MigrationError.installKeyBackupMismatch(path: s.keyURL.path, backup: s.recordURL.path)) {
            try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup)
        }
        var after = stat(); try #require(lstat(s.keyURL.path, &after) == 0)
        #expect(after.st_ino == before.st_ino)
        #expect(mode(s.keyURL) == 0o640)
        #expect(try Data(contentsOf: s.keyURL) == other)
    }

    @Test func repairResultIsMode0600FromWiderFile() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        try Data("short".utf8).write(to: s.keyURL)
        #expect(chmod(s.keyURL.path, 0o644) == 0)
        var before = stat(); try #require(lstat(s.keyURL.path, &before) == 0)
        #expect(try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup) == .replaced)
        try expectPublishedReplacement(s, replacing: before)
        #expect(try Data(contentsOf: s.keyURL) == key)
    }

    @Test func repairLeavesEqualKeyFileUnchanged() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        var before = stat(); try #require(lstat(s.keyURL.path, &before) == 0)
        #expect(try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup) == .unchanged)
        var after = stat(); try #require(lstat(s.keyURL.path, &after) == 0)
        #expect(after.st_ino == before.st_ino)
        #expect(after.st_mtimespec.tv_sec == before.st_mtimespec.tv_sec)
        #expect(after.st_mtimespec.tv_nsec == before.st_mtimespec.tv_nsec)
        #expect(try Data(contentsOf: s.keyURL) == key)
    }

    @Test func repairRecreatesAbsentKeyFile() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        try FileManager.default.removeItem(at: s.keyURL)
        #expect(try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup) == .recreated)
        try #require(entryExists(s.keyURL), "repair must recreate db.key")
        #expect(try Data(contentsOf: s.keyURL) == key)
        #expect(mode(s.keyURL) == 0o600)
    }

    @Test func repairRefusesSymlinkAtKeyPath() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        try FileManager.default.removeItem(at: s.keyURL)
        let target = s.root.appendingPathComponent("target-file")
        let bytes = Data("seven b".utf8)
        try bytes.write(to: target)
        try FileManager.default.createSymbolicLink(at: s.keyURL, withDestinationURL: target)
        #expect(throws: MigrationError.installKeyPathOccupied(path: s.keyURL.path, kind: "symbolic link")) {
            try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(entryFileType(s.keyURL) == S_IFLNK)
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: s.keyURL.path) == target.path)
        #expect(try Data(contentsOf: target) == bytes)
    }

    @Test func repairRefusesDirectoryAtKeyPath() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        try FileManager.default.removeItem(at: s.keyURL)
        try KeyPathOccupant.directory.plant(in: s)
        #expect(throws: MigrationError.installKeyPathOccupied(path: s.keyURL.path, kind: "directory")) {
            try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup)
        }
        try KeyPathOccupant.directory.assertIntact(in: s, target: nil)
    }

    @Test func repairRefusesFifoAtKeyPath() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        try FileManager.default.removeItem(at: s.keyURL)
        try #require(mkfifo(s.keyURL.path, 0o600) == 0, "mkfifo must succeed")
        #expect(throws: MigrationError.installKeyPathOccupied(path: s.keyURL.path, kind: "other")) {
            try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(entryFileType(s.keyURL) == S_IFIFO)
    }

    @Test func repairRefusesKeyDifferingFromBackupRecord() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        var other = key; other[0] ^= 0xff
        let bytes = Data("seven b".utf8)
        try bytes.write(to: s.keyURL)
        let record = try Data(contentsOf: s.recordURL)
        #expect(throws: MigrationError.installKeyBackupMismatch(path: s.keyURL.path, backup: s.recordURL.path)) {
            try Migrator.repairInstallKey(other, inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(try Data(contentsOf: s.keyURL) == bytes)
        #expect(try Data(contentsOf: s.recordURL) == record)
    }

    @Test func repairRefusesAbsentBackupRecord() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let bytes = Data("seven b".utf8)
        try bytes.write(to: s.keyURL)
        #expect(throws: MigrationError.installKeyUnavailable(path: s.recordURL.path, detail: "the backup record is absent")) {
            try Migrator.repairInstallKey(randomKey(), inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(try Data(contentsOf: s.keyURL) == bytes)
        #expect(!entryExists(s.backupFolder))
    }

    @Test func repairLeavesNoStagingTemp() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        try Data("seven b".utf8).write(to: s.keyURL)
        #expect(try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup) == .replaced)
        #expect(try entryNames(s.keyDir) == ["db.key"])
        #expect(try Data(contentsOf: s.keyURL) == key)
        var other = key; other[0] ^= 0xff
        try other.write(to: s.keyURL)
        #expect(throws: MigrationError.installKeyBackupMismatch(path: s.keyURL.path, backup: s.recordURL.path)) {
            try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(try entryNames(s.keyDir) == ["db.key"])
        #expect(try Data(contentsOf: s.keyURL) == other)
    }

    @Test("repair failure after staging removes the temp and keeps db.key")
    func repairFailureAfterStagingRemovesTempAndKeepsKeyFile() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        let unusable = Data("seven b".utf8)
        try unusable.write(to: s.keyURL)
        var before = stat(); try #require(lstat(s.keyURL.path, &before) == 0)
        let expected = MigrationError.installKeyUnavailable(
            path: s.keyURL.path, detail: "repair: \(Migrator.osErrorText(code: EIO))")
        var stagedPath: String?

        #expect(throws: expected) {
            try Migrator.repairInstallKey(
                key, inDirectory: s.keyDir, backup: s.backup,
                publish: { temp, _ in
                    // The temp is staged in the key directory, at 0600, before publish runs.
                    stagedPath = temp
                    let url = URL(fileURLWithPath: temp)
                    #expect(entryExists(url), "the temp exists when publish runs")
                    #expect(url.lastPathComponent.hasPrefix(".db.key.repair-"))
                    #expect(mode(url) == 0o600)
                    return EIO
                })
        }

        let temp = try #require(stagedPath, "publish was never called")
        #expect(!entryExists(URL(fileURLWithPath: temp)), "the temp is removed after the failed publish")
        let names = try entryNames(s.keyDir)
        #expect(names == ["db.key"], "no staging temp remains in the key directory")
        #expect(try Data(contentsOf: s.keyURL) == unusable)
        var after = stat(); try #require(lstat(s.keyURL.path, &after) == 0)
        #expect(after.st_ino == before.st_ino)
    }
}

#endif
