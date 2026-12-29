// AtomicKeyCreateTests+StaleTemps.swift
//
// Atomic key create (K7-K9): a stale create temp left by a crash blocks remove, is
// ignored by load, and repair leaves none.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]AtomicKeyCreateTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

extension AtomicKeyCreateTests {

    /// K7: a stale create temp left by a crash is an entry other than `db.key`, so
    /// remove refuses (R-45) naming it; deleting it by hand clears the refusal.
    @Test("K7 remove reports a stale create temp as in use")
    func removeReportsAStaleCreateTempAsInUse() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        let tempName = ".db.key.create-0123456789abcdef"
        let temp = s.keyDir.appendingPathComponent(tempName)
        let tempBytes = Data("stale".utf8)
        try tempBytes.write(to: temp)

        #expect(throws: MigrationError.installKeyDirectoryInUse(path: s.keyURL.path, entry: tempName)) {
            try Migrator.removeInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(try Data(contentsOf: s.keyURL) == key, "the key file is left")
        #expect(entryExists(s.recordURL), "the record is left")
        #expect(try Data(contentsOf: temp) == tempBytes, "the temp is left")

        try FileManager.default.removeItem(at: temp)
        try Migrator.removeInstallKey(inDirectory: s.keyDir, backup: s.backup)
        #expect(!entryExists(s.keyURL))
        #expect(!entryExists(s.recordURL))
    }

    /// K8: load never reads a stale create temp; it recreates `db.key` from the
    /// backup and leaves the temp as it was.
    @Test("K8 load ignores a stale create temp")
    func loadIgnoresAStaleCreateTemp() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        try FileManager.default.removeItem(at: s.keyURL)
        let temp = s.keyDir.appendingPathComponent(".db.key.create-0123456789abcdef")
        var other = key; other[0] ^= 0xff
        try other.write(to: temp)

        let loaded = try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)

        #expect(loaded == Migrator.LoadedInstallKey(key: key, source: .recreatedFromBackup))
        #expect(try Data(contentsOf: s.keyURL) == key, "db.key holds the backup key")
        #expect(try Data(contentsOf: temp) == other, "the temp is unchanged")
    }

    /// K9: repair of an absent `db.key` recreates it through the create path and
    /// leaves no temp.
    @Test("K9 repair recreate leaves no temp")
    func repairRecreateLeavesNoTemp() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        try FileManager.default.removeItem(at: s.keyURL)

        #expect(try Migrator.repairInstallKey(key, inDirectory: s.keyDir, backup: s.backup) == .recreated)

        #expect(try entryNames(s.keyDir) == ["db.key"])
        #expect(mode(s.keyURL) == 0o600)
        let bytes = try Data(contentsOf: s.keyURL)
        #expect(bytes.count == 32)
        #expect(bytes == key)
    }
}

#endif
