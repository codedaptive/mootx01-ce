// CreateInstallKeyTests.swift
//
// createInstallKey (R-12 K-1, K-4): a new key file and its backup record, and the
// refusals when either already exists or the key path is occupied.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]CreateInstallKeyTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("createInstallKey (R-12 K-1, K-4)")
struct CreateInstallKeyTests {

    @Test("success: key file and record written, both 0600, folder 0700")
    func success() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }

        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)

        #expect(key.count == 32)
        #expect(try Data(contentsOf: s.keyURL) == key)
        #expect(mode(s.keyURL) == 0o600)
        var expected = key
        expected.append(contentsOf: Array(s.keyDir.path.utf8))
        #expect(try Data(contentsOf: s.recordURL) == expected)
        #expect(mode(s.recordURL) == 0o600)
        #expect(mode(s.backupFolder) == 0o700)
        #expect(try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
            == Migrator.LoadedInstallKey(key: key, source: .keyFile))
    }

    @Test("key file exists: installKeyExists, key untouched")
    func keyExists() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey()
        try key.write(to: s.keyURL)

        #expect(throws: MigrationError.installKeyExists(path: s.keyURL.path)) {
            try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(try Data(contentsOf: s.keyURL) == key)
        #expect(!entryExists(s.recordURL))
    }

    @Test("backup record exists: installKeyExists, no key file made, record untouched")
    func recordExists() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try s.writeRecord(randomKey())
        let recordBefore = try Data(contentsOf: s.recordURL)

        #expect(throws: MigrationError.installKeyExists(path: s.recordURL.path)) {
            try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(!entryExists(s.keyURL))
        #expect(try Data(contentsOf: s.recordURL) == recordBefore)
    }

    @Test("link or directory at the key path: installKeyPathOccupied, left intact",
          arguments: KeyPathOccupant.allCases)
    func occupied(_ occupant: KeyPathOccupant) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let target = try occupant.plant(in: s)

        #expect(throws: MigrationError.installKeyPathOccupied(
            path: s.keyURL.path, kind: occupant.expectedKind)) {
            try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        try occupant.assertIntact(in: s, target: target)
        #expect(!entryExists(s.backupFolder))
    }

    @Test("backup folder 0755: loud installKeyUnavailable, no key file made")
    func looseBackupFolder() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try FileManager.default.createDirectory(at: s.backupFolder, withIntermediateDirectories: false)
        #expect(chmod(s.backupFolder.path, 0o755) == 0)

        let error = #expect(throws: MigrationError.self) {
            try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        guard case let .installKeyUnavailable(_, detail) = error else {
            Issue.record("expected installKeyUnavailable, got \(String(describing: error))")
            return
        }
        #expect(detail.contains("chmod 700"))
        #expect(!entryExists(s.keyURL))
    }
}

#endif
