// RemoveInstallKeyTests+StagingTemps.swift
//
// removeInstallKey (R-33): the sweep of this directory's backup staging temps, and
// the refusals when a temp or the folder blocks it.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]RemoveInstallKeyTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// A non-regular entry planted under a staging-temp name for F2. Neither is a
/// temp a write could have left, so the removal refuses rather than deleting.
enum StagingTempOccupant: CaseIterable, CustomTestStringConvertible {
    case directory, danglingLink
    var testDescription: String { self == .directory ? "directory" : "dangling link" }
}

extension RemoveInstallKeyTests {

    /// A staging temp of this directory, left by an interrupted write, goes with
    /// the record: one is a hard link to the record (the shape a publish takes)
    /// and one is a plain file. Both hold key bytes.
    @Test("removal sweeps this directory's staging temps: a hard link and a plain file")
    func sweepsStagingTemps() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        _ = try Migrator.createInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        let name = Migrator.installKeyBackupRecordName(forDirectory: scratch.keyDir)
        let linked = scratch.backupFolder.appendingPathComponent(".\(name).0123456789abcdef.tmp")
        try FileManager.default.linkItem(at: scratch.recordURL, to: linked)
        let plain = scratch.backupFolder.appendingPathComponent(".\(name).fedcba9876543210.tmp")
        try Data("partial record".utf8).write(to: plain)
        try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        let left = try FileManager.default.contentsOfDirectory(atPath: scratch.backupFolder.path)
        #expect(left.isEmpty, "the temps go with the record; left: \(left)")
    }

    /// A staging temp with no record beside it (a crash before the publish that
    /// would have made the record) is deleted too: the sweep does not depend on a
    /// record being present.
    @Test("a staging temp with no record beside it is deleted too")
    func sweepsTempWithNoRecord() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try randomKey().write(to: scratch.keyURL)
        try FileManager.default.createDirectory(at: scratch.backupFolder, withIntermediateDirectories: false)
        #expect(chmod(scratch.backupFolder.path, 0o700) == 0)
        let name = Migrator.installKeyBackupRecordName(forDirectory: scratch.keyDir)
        let temp = scratch.backupFolder.appendingPathComponent(".\(name).0123456789abcdef.tmp")
        try Data("partial".utf8).write(to: temp)
        try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        #expect(!entryExists(scratch.keyURL))
        #expect(!entryExists(temp), "the temp is swept")
    }

    /// Only this directory's temps are swept. Another directory's temp, and
    /// names close to the pattern but not exactly it (short or non-hex suffix, no
    /// leading dot, another suffix), stay in the folder. An uppercase suffix is
    /// covered by `sweepLeavesUppercaseNearMiss`.
    @Test("another directory's temp and near-miss names stay; only this directory's temp goes")
    func sweepLeavesOthers() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        _ = try Migrator.createInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        let name = Migrator.installKeyBackupRecordName(forDirectory: scratch.keyDir)
        let own = scratch.backupFolder.appendingPathComponent(".\(name).0123456789abcdef.tmp")
        try FileManager.default.linkItem(at: scratch.recordURL, to: own)
        // The names differ from `own` in more than case. On a case-insensitive
        // volume an uppercase variant of `own` is the same file as `own`, a hard
        // link to the record, so writing it would write the record.
        let others = [
            ".fedcba9876543210.0123456789abcdef.tmp",
            ".\(name).0123456789abcdeg.tmp",
            ".\(name).0123456789abcde.tmp",
            "\(name).0123456789abcdef.tmp",
            ".\(name).0123456789abcdef.tmp.bak",
        ]
        for other in others {
            try Data("left alone".utf8).write(to: scratch.backupFolder.appendingPathComponent(other))
        }
        try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        let left = try FileManager.default.contentsOfDirectory(atPath: scratch.backupFolder.path).sorted()
        #expect(left == others.sorted(), "left: \(left)")
    }

    @Test("a valid temp is swept and an uppercase near miss stays")
    func sweepLeavesUppercaseNearMiss() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        _ = try Migrator.createInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        let name = Migrator.installKeyBackupRecordName(forDirectory: scratch.keyDir)
        // No hard link to the record is planted. The valid temp and the near miss
        // differ in more than case, so they are two files on every volume.
        let valid = ".\(name).fedcba9876543210.tmp"
        let nearMiss = ".\(name).0123456789ABCDEF.tmp"
        try Data("swept".utf8).write(to: scratch.backupFolder.appendingPathComponent(valid))
        try Data("left alone".utf8).write(to: scratch.backupFolder.appendingPathComponent(nearMiss))
        try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        let left = try FileManager.default.contentsOfDirectory(atPath: scratch.backupFolder.path)
        #expect(left == [nearMiss], "left: \(left)")
    }

    /// A backup folder that cannot be listed stops the removal at the record
    /// location, because the listing cannot prove the folder holds no temp of
    /// this record. Mode 0300 gives the owner write and search but no read: the
    /// folder check passes and the listing fails. The listing is a check that
    /// runs before any deletion, so the key file and the record, both planted
    /// here, are left in place.
    @Test("an unlistable backup folder stops the removal at the record location",
          .enabled(if: notRoot, rootReason))
    func unlistableFolderRefused() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try randomKey().write(to: scratch.keyURL)
        try scratch.writeRecord(randomKey())
        #expect(chmod(scratch.backupFolder.path, 0o300) == 0)
        defer { _ = chmod(scratch.backupFolder.path, 0o700) }
        do {
            try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
            Issue.record("an unlistable backup folder must stop the removal")
        } catch let MigrationError.installKeyUnavailable(path, detail) {
            #expect(path == scratch.recordURL.path)
            #expect(detail.hasPrefix("remove the key backup: "), "\(detail)")
        }
        #expect(entryExists(scratch.keyURL), "the key file is left: the listing is checked first")
        #expect(entryExists(scratch.recordURL), "the record is left")
    }

    /// A staging temp that cannot be unlinked stops the removal at the record
    /// location and is left as found. Mode 0500 keeps the folder listable, so the
    /// temp is found and its unlink is refused. No record is planted, so the
    /// unlink of the temp is the only step that can fail.
    @Test("an undeletable staging temp stops the removal at the record location",
          .enabled(if: notRoot, rootReason))
    func undeletableTempRefused() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try randomKey().write(to: scratch.keyURL)
        try FileManager.default.createDirectory(at: scratch.backupFolder, withIntermediateDirectories: false)
        #expect(chmod(scratch.backupFolder.path, 0o700) == 0)
        let name = Migrator.installKeyBackupRecordName(forDirectory: scratch.keyDir)
        let temp = scratch.backupFolder.appendingPathComponent(".\(name).0123456789abcdef.tmp")
        try Data("partial".utf8).write(to: temp)
        #expect(chmod(scratch.backupFolder.path, 0o500) == 0)
        defer { _ = chmod(scratch.backupFolder.path, 0o700) }
        do {
            try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
            Issue.record("an undeletable staging temp must stop the removal")
        } catch let MigrationError.installKeyUnavailable(path, detail) {
            #expect(path == scratch.recordURL.path)
            #expect(detail.hasPrefix("remove the key backup: "), "\(detail)")
        }
        #expect(entryExists(temp), "the temp that could not be unlinked is left")
    }

    /// F2: the check phase lstats each staging temp of this directory before any
    /// deletion. A directory or a link at such a name refuses the removal with
    /// `installKeyUnavailable` naming that temp, and nothing is deleted: the key
    /// file, the record and the planted entry all stay.
    @Test("F2 a staging temp that is not a regular file refuses the removal; nothing is deleted",
          arguments: StagingTempOccupant.allCases)
    func nonRegularStagingTempRefused(_ occupant: StagingTempOccupant) throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        let name = Migrator.installKeyBackupRecordName(forDirectory: scratch.keyDir)
        let temp = scratch.backupFolder.appendingPathComponent(".\(name).0123456789abcdef.tmp")
        switch occupant {
        case .directory:
            try FileManager.default.createDirectory(at: temp, withIntermediateDirectories: false)
        case .danglingLink:
            try FileManager.default.createSymbolicLink(
                at: temp, withDestinationURL: scratch.root.appendingPathComponent("nowhere"))
        }
        #expect(throws: MigrationError.installKeyUnavailable(
            path: temp.path, detail: "the key backup staging temp is not a regular file")) {
            try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        }
        #expect(try Data(contentsOf: scratch.keyURL) == key, "the key file is left")
        #expect(entryExists(scratch.recordURL), "the record is left")
        #expect(entryExists(temp), "the planted entry is left")
    }
}

#endif
