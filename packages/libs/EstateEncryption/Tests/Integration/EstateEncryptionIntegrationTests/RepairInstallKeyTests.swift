// RepairInstallKeyTests.swift (integration group)
//
// C2 of repairInstallKey: a close error on the production staging temp is reported, db.key is
// kept and no temp remains. It stages and closes real files through the production seams. The
// key-custody integration tests are this file, BackupRecordPublishTests.swift and
// BackupRecordPublishTests+RenamePublish.swift; the rest of the custody tests are unit tests in
// Tests/EstateEncryptionTests. Every function under test is fenced behind MOOTX01_HARNESS_KEYFILE,
// as are these tests. Run them with the trait:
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
// CustodyScratch and the lstat probes come from the EstateEncryptionTestSupport target.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("repairInstallKey")
struct RepairInstallKeyTests {
    /// C2: the production fill stages the repair temp, and its close step reports
    /// EIO. The repair is `installKeyUnavailable` at the key path with the
    /// `repair:` detail, publish never runs, db.key keeps its 5 bytes, and no
    /// `.db.key.repair-*` temp remains.
    @Test("C2 a close error on the repair staging temp is reported; db.key kept, no temp")
    func repairStagingCloseErrorKeepsKeyFile() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        let unusable = Data("short".utf8)
        try unusable.write(to: s.keyURL)
        let expected = MigrationError.installKeyUnavailable(
            path: s.keyURL.path, detail: "repair: \(Migrator.osErrorText(code: EIO))")
        var publishCalled = false

        #expect(throws: expected) {
            try Migrator.repairInstallKey(
                key, inDirectory: s.keyDir, backup: s.backup,
                fill: { fd, b in Migrator.fillTemp(fd, b, close: closeThenReportEIO) },
                publish: { _, _ in
                    publishCalled = true
                    return 0
                })
        }

        #expect(!publishCalled, "a failed staging never publishes")
        #expect(try Data(contentsOf: s.keyURL) == unusable)
        #expect(try entryNames(s.keyDir).filter { $0.hasPrefix(".db.key.repair-") } == [],
                "no repair temp remains")
        #expect(try entryNames(s.keyDir) == ["db.key"])
    }
}

#endif
