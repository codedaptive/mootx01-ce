// BackupRecordPublishTests.swift
//
// Backup record write: temp, then link or no-replace rename (A1-A5, P1).
//
// writeBackupRecordFile stages the record bytes in a temp sibling (`fill` pins
// 0600, writes, fsyncs and closes, close result observed), then publishes the
// temp at the record name with a hard link, which fails when any entry already
// holds that name. When the link is unsupported (EPERM, EXDEV, ENOTSUP or
// EOPNOTSUPP) the temp is moved to the record name by a no-replace rename
// (renamex_np with RENAME_EXCL), which also refuses any entry at the name. When
// the rename is unsupported too (ENOTSUP, EOPNOTSUPP, EINVAL, ENOSYS) the write refuses:
// `.noAtomicPublish(errno)`, never a write in place (F1). The vectors plant the
// record name by hand, so the publish step is what is under test. The `publish`
// seam injects failures and observes calls.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]BackupRecordPublishTests/"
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

@Suite("writeBackupRecordFile: temp, then link or no-replace rename (A1-A5, P1)")
struct BackupRecordPublishTests {

    @Test("A1 success: the folder lists exactly the record, bytes as given, 0600, one link")
    func helperSuccess() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        var bytes = randomKey()
        bytes.append(contentsOf: Array(s.keyDir.path.utf8))

        #expect(Migrator.writeBackupRecordFile(bytes, inFolder: s.backupFolder, recordName: name)
            == .written)

        #expect(try entryNames(s.backupFolder) == [name])
        #expect(try Data(contentsOf: s.recordURL) == bytes)
        #expect(mode(s.recordURL) == 0o600)
        #expect(linkCount(s.recordURL) == 1)
    }

    @Test("A2 over a regular record: exists, planted bytes intact, no temp left")
    func helperRegularRecord() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        let planted = Data("planted record bytes".utf8)
        try planted.write(to: s.recordURL)

        #expect(Migrator.writeBackupRecordFile(randomKey(), inFolder: s.backupFolder, recordName: name)
            == .exists)

        #expect(try Data(contentsOf: s.recordURL) == planted)
        #expect(try entryNames(s.backupFolder) == [name])
    }

    @Test("A3 over a dangling link at the record name: exists, link unchanged, no temp left")
    func helperDanglingLink() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        let target = s.root.appendingPathComponent("nowhere")
        try FileManager.default.createSymbolicLink(at: s.recordURL, withDestinationURL: target)

        #expect(Migrator.writeBackupRecordFile(randomKey(), inFolder: s.backupFolder, recordName: name)
            == .exists)

        #expect(entryFileType(s.recordURL) == S_IFLNK)
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: s.recordURL.path)
            == target.path)
        #expect(try entryNames(s.backupFolder) == [name])
    }

    @Test("A4 with a publish that fails with EIO: failed(EIO), nothing at the record name, folder empty")
    func helperPublishFails() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent

        let outcome = Migrator.writeBackupRecordFile(
            randomKey(), inFolder: s.backupFolder, recordName: name,
            publish: { _, _ in EIO })

        #expect(outcome == .failed(EIO))
        #expect(!entryExists(s.recordURL))
        #expect(try entryNames(s.backupFolder).isEmpty)
    }

    @Test("A5 the temp is a dot-named sibling in the folder, and is removed after return")
    func helperTempName() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try makeBackupFolder(s)
        let name = s.recordURL.lastPathComponent
        var seenTemp: String?
        var seenFinal: String?
        var tempListedDuringPublish = false

        let outcome = Migrator.writeBackupRecordFile(
            randomKey(), inFolder: s.backupFolder, recordName: name,
            publish: { temp, final in
                seenTemp = temp
                seenFinal = final
                let listed = (try? entryNames(s.backupFolder)) ?? []
                tempListedDuringPublish = listed.contains(URL(fileURLWithPath: temp).lastPathComponent)
                return 0
            })

        #expect(outcome == .written)
        guard let temp = seenTemp else {
            Issue.record("publish was never called")
            return
        }
        #expect(isRecordTemp(URL(fileURLWithPath: temp).lastPathComponent, record: name))
        #expect(tempListedDuringPublish, "the temp sits in the backup folder while it is published")
        #expect(seenFinal.map { URL(fileURLWithPath: $0).lastPathComponent } == name)
        #expect(!entryExists(URL(fileURLWithPath: temp)), "the temp is removed after return")
    }

    /// P1: the refusal phrase is pinned byte for byte; the Rust port's
    /// `install_key_phrase::backup_links_unsupported` carries the same text.
    @Test("P1 the backup-links-unsupported phrase is pinned")
    func backupLinksUnsupportedPhraseIsPinned() {
        #expect(Migrator.InstallKeyPhrase.backupLinksUnsupported("X")
            == "the key backup folder can hold neither a hard link nor a no-replace rename, which the atomic backup write needs: X")
    }
}

#endif
