// BackupRecordPublishTests.swift (integration group)
//
// The backup record write's staging: every temp name taken is `exists` (A8), a close error on
// the staging temp is `failed(EIO)` (C1), and `fillTemp` returns the first failed step's errno
// (C3). The F1 publish vectors V1 to V6 are in BackupRecordPublishTests+RenamePublish.swift.
// These tests stage, close, link or rename real files through the production seams. Every
// function under test is fenced behind MOOTX01_HARNESS_KEYFILE, as are these tests. Run them
// with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption GROUP=integration \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]BackupRecordPublishTests/ --filter [./]RepairInstallKeyTests/"
//
// Filters name the 2 top-level suites; the suite names match the unit tests', so the same
// filters select the unit suites too. Add any new suite in these files to the filters.
// R-317: Test writes stay under fresh CustodyScratch UUID roots in
// FileManager.default.temporaryDirectory ($TMPDIR, not HOME). Nothing reads HOME or
// calls a Keychain API.
//
// The helpers shared with the unit tests (CustodyScratch, makeBackupFolder, PublishInjectedErrno
// and the lstat probes) come from the EstateEncryptionTestSupport target.
//
// Backup record write: temp, then link or no-replace rename (A8, F1, C1, C3)
//
// writeBackupRecordFile stages the record bytes in a temp sibling (`fill` pins
// 0600, writes, fsyncs and closes, close result observed), then publishes the
// temp at the record name with a hard link, which fails when any entry already
// holds that name. When the link is unsupported (EPERM, EXDEV, ENOTSUP or
// EOPNOTSUPP) the temp is moved to the record name by a no-replace rename
// (renamex_np with RENAME_EXCL), which also refuses any entry at the name. When
// the rename is unsupported too (ENOTSUP, EOPNOTSUPP, EINVAL, ENOSYS) the write refuses:
// `.noAtomicPublish(errno)`, never a write in place (F1). The vectors plant the
// record name by hand, so the publish step is what is under test. The `fill`,
// `publish` and `renameNoReplace` seams inject failures and observe calls.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("writeBackupRecordFile: temp, then link or no-replace rename (A8, C1, C3, F1 V1-V6)")
struct BackupRecordPublishTests {

    /// A8: every attempt at a free temp name finding its name taken is `exists`,
    /// never `failed(EEXIST)`, as the Rust port reports it. The suffix source
    /// returns the same sixteen zeros on every draw and that one temp name is
    /// planted, so all eight `O_EXCL` opens fail with EEXIST. The suffix is drawn
    /// exactly eight times, the link is never tried, and the planted entry keeps
    /// its bytes as the only entry in the folder. Through `writeBackupRecord`,
    /// given the same suffix source, the error is `installKeyExists` naming the
    /// record, again after eight draws and with the folder unchanged.
    @Test("A8 every temp name taken is exists after eight draws; the planted temp is kept, nothing published")
    func everyTempNameTakenIsExists() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        let suffix = "0000000000000000"
        let taken = s.backupFolder.appendingPathComponent(".\(name).\(suffix).tmp")
        let planted = Data("another writer's temp".utf8)
        try planted.write(to: taken)
        var draws = 0
        var publishCalled = false

        let outcome = Migrator.writeBackupRecordFile(
            randomKey(), inFolder: s.backupFolder, recordName: name,
            publish: { _, _ in
                publishCalled = true
                return 0
            },
            tempSuffix: {
                draws += 1
                return suffix
            })

        #expect(outcome == .exists)
        #expect(draws == 8, "one suffix per attempt, every attempt made")
        #expect(!publishCalled, "no temp was opened, so nothing is published")
        #expect(try Data(contentsOf: taken) == planted, "the planted temp keeps its bytes")
        #expect(try entryNames(s.backupFolder) == [taken.lastPathComponent])

        draws = 0
        publishCalled = false
        do {
            try Migrator.writeBackupRecord(
                randomKey(), for: s.keyDir, backup: s.backup,
                publish: { _, _ in
                    publishCalled = true
                    return 0
                },
                tempSuffix: {
                    draws += 1
                    return suffix
                })
            Issue.record("every temp name taken must throw installKeyExists")
        } catch let error as MigrationError {
            #expect(error == .installKeyExists(path: s.recordURL.path))
        }
        #expect(draws == 8, "the entry point makes every attempt too")
        #expect(!publishCalled, "nothing is published through the entry point")
        #expect(try Data(contentsOf: taken) == planted)
        #expect(try entryNames(s.backupFolder) == [taken.lastPathComponent],
                "no record and no new temp after the entry point")
    }

    // MARK: C1: a close error on the staging temp

    /// C1: the production fill stages the temp, and its close step reports EIO.
    /// The outcome is `failed(EIO)`, the link is never tried, nothing is at the
    /// record name and the temp is gone. Through `writeBackupRecord` the error is
    /// `installKeyUnavailable` at the record path with the `write the key backup:`
    /// detail.
    @Test("C1 a close error on the backup staging temp is failed(EIO); no record, no temp")
    func stagingCloseErrorIsReported() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        var publishCalled = false

        let outcome = Migrator.writeBackupRecordFile(
            randomKey(), inFolder: s.backupFolder, recordName: name,
            fill: { fd, b in Migrator.fillTemp(fd, b, close: closeThenReportEIO) },
            publish: { _, _ in
                publishCalled = true
                return 0
            })

        #expect(outcome == .failed(EIO))
        #expect(!publishCalled, "a failed staging never publishes")
        #expect(!entryExists(s.recordURL))
        #expect(try entryNames(s.backupFolder).isEmpty, "no temp is left")

        let expected = MigrationError.installKeyUnavailable(
            path: s.recordURL.path,
            detail: "write the key backup: \(Migrator.osErrorText(code: EIO))")
        #expect(throws: expected) {
            try Migrator.writeBackupRecord(
                randomKey(), for: s.keyDir, backup: s.backup,
                fill: { fd, b in Migrator.fillTemp(fd, b, close: closeThenReportEIO) })
        }
        #expect(try entryNames(s.backupFolder).isEmpty, "no record and no temp after the entry point")
    }

    /// C3: the first error wins. A descriptor opened read-only makes the write
    /// fail with EBADF; the close step then reports EIO, and `fillTemp` returns
    /// EBADF, not EIO. The close step still runs, so the descriptor is closed.
    @Test("C3 fillTemp returns the first failed step's errno: EBADF from the write, not the close's EIO")
    func fillTempFirstErrorWins() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let path = s.backupFolder.appendingPathComponent("readonly").path
        let created = open(path, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW, 0o600)
        try #require(created >= 0)
        _ = Darwin.close(created)
        let fd = open(path, O_RDONLY | O_NOFOLLOW)
        try #require(fd >= 0)
        var closeCalled = false

        let code = Migrator.fillTemp(fd, randomKey(), close: { fd in
            closeCalled = true
            return closeThenReportEIO(fd)
        })

        #expect(code == EBADF, "the write's EBADF is returned, got \(code)")
        #expect(closeCalled, "the close step runs after an earlier failure")
    }
}

#endif
