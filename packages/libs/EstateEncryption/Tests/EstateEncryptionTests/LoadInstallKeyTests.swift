// LoadInstallKeyTests.swift
//
// loadInstallKey (R-12 K-2 to K-7): the key file, its backup record, and the K-7
// refusal text.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]LoadInstallKeyTests/"
//
// R-317: test writes stay under fresh CustodyScratch UUID roots in
// FileManager.default.temporaryDirectory ($TMPDIR, not HOME), except for
// privateTmpRecreated: it writes its key and backup record under its own
// /private/tmp/ee-keycustody-<UUID>/, removes and re-creates estates/, and removes
// the whole tree at exit. Record-content path /somewhere/else is a value only.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("loadInstallKey (R-12 K-2..K-7)")
struct LoadInstallKeyTests {

    @Test("unreadable key file + good backup: restoredFromBackup, file untouched",
          .enabled(if: notRoot, rootReason))
    func unreadableUsesBackup() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let fileBytes = randomKey(), backupKey = randomKey()
        try fileBytes.write(to: s.keyURL)
        try s.writeRecord(backupKey)
        #expect(chmod(s.keyURL.path, 0o000) == 0)

        let loaded = try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)

        #expect(loaded == Migrator.LoadedInstallKey(key: backupKey, source: .restoredFromBackup))
        #expect(mode(s.keyURL) == 0o000)
        #expect(chmod(s.keyURL.path, 0o600) == 0)
        #expect(try Data(contentsOf: s.keyURL) == fileBytes)
    }

    @Test("wrong-length key file + good backup: restoredFromBackup, file untouched")
    func wrongLengthUsesBackup() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let fileBytes = Data("seven b".utf8), backupKey = randomKey()
        try fileBytes.write(to: s.keyURL)
        #expect(chmod(s.keyURL.path, 0o640) == 0)
        try s.writeRecord(backupKey)

        let loaded = try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)

        #expect(loaded == Migrator.LoadedInstallKey(key: backupKey, source: .restoredFromBackup))
        #expect(try Data(contentsOf: s.keyURL) == fileBytes)
        #expect(mode(s.keyURL) == 0o640)
    }

    @Test("missing key + good backup: recreatedFromBackup, file 0600 with backup bytes")
    func missingRecreated() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let backupKey = randomKey()
        try s.writeRecord(backupKey)

        let loaded = try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)

        #expect(loaded == Migrator.LoadedInstallKey(key: backupKey, source: .recreatedFromBackup))
        #expect(try Data(contentsOf: s.keyURL) == backupKey)
        #expect(mode(s.keyURL) == 0o600)
    }

    @Test("key and backup both missing: installKeyUnrecoverable, nothing created")
    func bothMissing() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }

        let error = #expect(throws: MigrationError.self) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        guard case let .installKeyUnrecoverable(path, backup, _) = error else {
            Issue.record("expected installKeyUnrecoverable, got \(String(describing: error))")
            return
        }
        #expect(path == s.keyURL.path)
        #expect(backup == s.recordURL.path)
        #expect(error!.description.contains("will not make a new key"))
        #expect(!entryExists(s.keyURL))
        #expect(!entryExists(s.backupFolder))
    }

    /// The whole K-7 message for `keyPath` / `record` with `detail`, built
    /// here from the literal text so the library's own description is not
    /// what checks it.
    private func fixIt(_ keyPath: String, _ record: String, _ detail: String) -> String {
        "the estate key at \(keyPath) cannot be read and no usable backup was found at "
            + "\(record) (\(detail)). MOOTx01 will not make a new key: a new key cannot open "
            + "estates encrypted with the old one. Restore db.key (32 bytes, owner-only) to "
            + "\(keyPath) from your own copy, or restore the backup to \(record), then start again."
    }

    @Test("K-7 text parity: absent key + absent backup renders the full message")
    func absentAbsentText() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let error = #expect(throws: MigrationError.self) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(error?.description == fixIt(
            s.keyURL.path, s.recordURL.path,
            "the key file is absent; the backup record is absent"))
    }

    @Test("K-7 text parity: 5-byte key + absent backup renders the full message")
    func shortAbsentText() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try Data("short".utf8).write(to: s.keyURL)
        let error = #expect(throws: MigrationError.self) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(error?.description == fixIt(
            s.keyURL.path, s.recordURL.path,
            "the key file is 5 bytes, expected 32; the backup record is absent"))
    }

    @Test("K-6 under /private/tmp: create, remove the key directory, load recreates from backup")
    func privateTmpRecreated() throws {
        // `/private/tmp` is where Foundation's path standardising drops
        // `/private` only while the path exists. The record written at create
        // (directory present) must be the one load reads (directory gone).
        let root = URL(fileURLWithPath: "/private/tmp/ee-keycustody-\(UUID().uuidString)",
                       isDirectory: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let keyDir = root.appendingPathComponent("estates", isDirectory: true)
        try FileManager.default.createDirectory(at: keyDir, withIntermediateDirectories: true)
        let backup = Migrator.InstallKeyBackup.directory(
            root.appendingPathComponent("key-backup", isDirectory: true))

        let key = try Migrator.createInstallKey(inDirectory: keyDir, backup: backup)
        #expect(Migrator.installKeyBackupDirectoryPath(keyDir) == keyDir.path)
        try FileManager.default.removeItem(at: keyDir)

        let loaded = try Migrator.loadInstallKey(inDirectory: keyDir, backup: backup)
        #expect(loaded == Migrator.LoadedInstallKey(key: key, source: .recreatedFromBackup))
    }

    @Test("an uninspectable key path (parent mode 000) is installKeyUnavailable, not unrecoverable",
          .enabled(if: notRoot, rootReason))
    func uninspectableKeyPath() throws {
        let s = try CustodyScratch()
        let locked = s.root.appendingPathComponent("locked", isDirectory: true)
        defer { _ = chmod(locked.path, 0o700); s.cleanUp() }
        let keyDir = locked.appendingPathComponent("estates", isDirectory: true)
        try FileManager.default.createDirectory(at: keyDir, withIntermediateDirectories: true)
        #expect(chmod(locked.path, 0o000) == 0)

        let error = #expect(throws: MigrationError.self) {
            try Migrator.loadInstallKey(inDirectory: keyDir, backup: s.backup)
        }
        _ = chmod(locked.path, 0o700)
        guard case let .installKeyUnavailable(path, _) = error else {
            Issue.record("expected installKeyUnavailable, got \(String(describing: error))")
            return
        }
        #expect(path == Migrator.installKeyURL(inDirectory: keyDir).path)
        #expect(!entryExists(s.backupFolder), "nothing written")
    }

    @Test("unreadable key + record for another directory (collision): unrecoverable")
    func collisionIsNoBackup() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try Data("short".utf8).write(to: s.keyURL)
        try s.writeRecord(randomKey(), forPath: "/somewhere/else")

        let error = #expect(throws: MigrationError.self) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        guard case .installKeyUnrecoverable = error else {
            Issue.record("expected installKeyUnrecoverable, got \(String(describing: error))")
            return
        }
        #expect(try Data(contentsOf: s.keyURL) == Data("short".utf8))
    }

    @Test("link or directory at the key path: installKeyPathOccupied, left intact",
          arguments: KeyPathOccupant.allCases)
    func occupied(_ occupant: KeyPathOccupant) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let backupKey = randomKey()
        try s.writeRecord(backupKey)
        let target = try occupant.plant(in: s)

        #expect(throws: MigrationError.installKeyPathOccupied(
            path: s.keyURL.path, kind: occupant.expectedKind)) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        try occupant.assertIntact(in: s, target: target)
        #expect(try Data(contentsOf: s.recordURL).prefix(32) == backupKey)
    }

    @Test("occupied key path wins over a bad backup folder (K-3: whatever the backup holds)")
    func occupiedBeatsBadBackup() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try FileManager.default.createDirectory(at: s.backupFolder, withIntermediateDirectories: false)
        #expect(chmod(s.backupFolder.path, 0o755) == 0)
        try KeyPathOccupant.directory.plant(in: s)

        #expect(throws: MigrationError.installKeyPathOccupied(path: s.keyURL.path, kind: "directory")) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
    }

    @Test("good key + absent backup: record written (key + path), 0600, folder 0700")
    func backupWritten() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey()
        try key.write(to: s.keyURL)

        let loaded = try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)

        #expect(loaded == Migrator.LoadedInstallKey(key: key, source: .keyFile))
        var expected = key
        expected.append(contentsOf: Array(s.keyDir.path.utf8))
        #expect(try Data(contentsOf: s.recordURL) == expected)
        #expect(mode(s.recordURL) == 0o600)
        #expect(mode(s.backupFolder) == 0o700)

        // A second load finds the matching record and changes nothing.
        let again = try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        #expect(again == Migrator.LoadedInstallKey(key: key, source: .keyFile))
        #expect(try Data(contentsOf: s.recordURL) == expected)
    }

    @Test("good key + differing backup: installKeyBackupMismatch, both untouched")
    func mismatch() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey(), other = randomKey()
        try key.write(to: s.keyURL)
        try s.writeRecord(other)
        let recordBefore = try Data(contentsOf: s.recordURL)

        #expect(throws: MigrationError.installKeyBackupMismatch(
            path: s.keyURL.path, backup: s.recordURL.path)) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(try Data(contentsOf: s.recordURL) == recordBefore)
        #expect(try Data(contentsOf: s.keyURL) == key)
    }

    @Test("backup folder with group/other bits (0755): loud installKeyUnavailable")
    func looseBackupFolderOnLoad() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey()
        try key.write(to: s.keyURL)
        try FileManager.default.createDirectory(at: s.backupFolder, withIntermediateDirectories: false)
        #expect(chmod(s.backupFolder.path, 0o755) == 0)

        let error = #expect(throws: MigrationError.self) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        guard case let .installKeyUnavailable(path, detail) = error else {
            Issue.record("expected installKeyUnavailable, got \(String(describing: error))")
            return
        }
        #expect(path == s.backupFolder.path)
        #expect(detail.contains("chmod 700"))
        #expect(!entryExists(s.recordURL))
        #expect(mode(s.backupFolder) == 0o755)
    }
}

#endif
