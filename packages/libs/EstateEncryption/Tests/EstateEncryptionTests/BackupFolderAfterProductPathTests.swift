// BackupFolderAfterProductPathTests.swift
//
// A6: after createInstallKey, and after loadInstallKey writes a missing record, the
// backup folder lists exactly the one record and no temp.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]BackupFolderAfterProductPathTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

@Suite("Backup folder after the product path (A6)")
struct BackupFolderAfterProductPathTests {

    @Test("createInstallKey: the backup folder lists exactly the one record, no temp")
    func createLeavesOneRecord() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }

        _ = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)

        #expect(try entryNames(s.backupFolder) == [s.recordURL.lastPathComponent])
    }

    @Test("loadInstallKey writes the missing record for a good key (K-5): the folder lists exactly the one record")
    func loadWritesOneRecord() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey()
        try key.write(to: s.keyURL)

        _ = try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)

        #expect(try entryNames(s.backupFolder) == [s.recordURL.lastPathComponent])
    }
}

#endif
