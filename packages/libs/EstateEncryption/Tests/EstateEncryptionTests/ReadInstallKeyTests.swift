// ReadInstallKeyTests.swift
//
// readInstallKey (R-266).
//
// A READ of db.key. It never mints a key, never touches the backup, never creates
// a directory and never follows a link. Each vector plants one state the read must
// classify. The tree is listed before and after, so a write anywhere under the
// scratch root shows up as a listing change.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]ReadInstallKeyTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// Every entry under `root`, recursively, one line each: relative path, inode, file
/// type, permission bits and size. Links are described, not followed. Equal listings
/// mean nothing under `root` was created, removed, replaced or re-permissioned.
private func treeListing(_ root: URL) throws -> [String] {
    let relatives = try FileManager.default.subpathsOfDirectory(atPath: root.path).sorted()
    var lines: [String] = []
    for relative in relatives {
        var info = stat()
        #expect(lstat(root.appendingPathComponent(relative).path, &info) == 0)
        lines.append("\(relative) ino=\(info.st_ino) type=\(info.st_mode & S_IFMT) "
            + "mode=\(info.st_mode & 0o7777) size=\(info.st_size)")
    }
    return lines
}

@Suite("readInstallKey (R-266)")
struct ReadInstallKeyTests {

    /// V1: a regular 32-byte key is returned as its bytes, and the file is unchanged.
    @Test("V1 regular 32-byte key: returns the bytes, file unchanged")
    func regularKeyReturned() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey()
        try key.write(to: s.keyURL)

        let returned = try Migrator.readInstallKey(inDirectory: s.keyDir)

        #expect(returned == key)
        #expect(try Data(contentsOf: s.keyURL) == key)
    }

    /// V2: an existing key directory with no key file is `installKeyUnavailable`,
    /// and the read creates nothing.
    @Test("V2 key absent, directory exists: installKeyUnavailable 'the key file is absent', tree unchanged")
    func absentKeyFile() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let before = try treeListing(s.root)

        let thrown = #expect(throws: MigrationError.self) {
            try Migrator.readInstallKey(inDirectory: s.keyDir)
        }
        let error = try #require(thrown)

        let expected = "install key at \(s.keyURL.path) is unavailable: the key file is absent"
        #expect(error == MigrationError.installKeyUnavailable(
            path: s.keyURL.path, detail: "the key file is absent"))
        #expect(String(describing: error) == expected)
        #expect(error.description == expected)
        #expect(try treeListing(s.root) == before, "a read writes nothing")
    }

    /// V2b: with the key directory itself absent, the same error. The read does not
    /// create the directory.
    @Test("V2b key directory absent: same installKeyUnavailable; directory still absent")
    func absentKeyDirectory() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try FileManager.default.removeItem(at: s.keyDir)
        let before = try treeListing(s.root)

        let thrown = #expect(throws: MigrationError.self) {
            try Migrator.readInstallKey(inDirectory: s.keyDir)
        }
        let error = try #require(thrown)

        #expect(error == MigrationError.installKeyUnavailable(
            path: s.keyURL.path, detail: "the key file is absent"))
        #expect(!entryExists(s.keyDir), "the read does not create the key directory")
        #expect(try treeListing(s.root) == before, "a read writes nothing")
    }

    /// V3: a key file of the wrong length is `installKeyMalformed`, and the file is
    /// unchanged.
    @Test("V3 5-byte key: installKeyMalformed(count: 5), description 'is 5 bytes, expected 32', file unchanged")
    func wrongLengthKeyFile() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let bytes = Data("short".utf8)
        try bytes.write(to: s.keyURL)

        let thrown = #expect(throws: MigrationError.self) {
            try Migrator.readInstallKey(inDirectory: s.keyDir)
        }
        let error = try #require(thrown)

        let expected = "install key at \(s.keyURL.path) is 5 bytes, expected 32"
        #expect(error == MigrationError.installKeyMalformed(path: s.keyURL.path, count: 5))
        #expect(String(describing: error) == expected)
        #expect(error.description == expected)
        #expect(try Data(contentsOf: s.keyURL) == bytes)
    }

    /// V4: a key file that cannot be read is `installKeyUnavailable`, with a detail
    /// that starts `the key file cannot be read:`. The file keeps its mode and bytes.
    @Test("V4 key file mode 000: installKeyUnavailable 'the key file cannot be read: ...'; file unchanged",
          .enabled(if: notRoot, rootReason))
    func unreadableKeyFile() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let bytes = randomKey()
        try bytes.write(to: s.keyURL)
        #expect(chmod(s.keyURL.path, 0o000) == 0)

        let thrown = #expect(throws: MigrationError.self) {
            try Migrator.readInstallKey(inDirectory: s.keyDir)
        }
        let error = try #require(thrown)
        guard case let .installKeyUnavailable(path, detail) = error else {
            Issue.record("expected installKeyUnavailable, got \(String(describing: error))")
            return
        }
        #expect(path == s.keyURL.path)
        #expect(detail.hasPrefix("the key file cannot be read: "))
        // Checked before the restore below, which is needed to read the bytes.
        #expect(mode(s.keyURL) == 0o000)
        #expect(chmod(s.keyURL.path, 0o600) == 0)
        #expect(try Data(contentsOf: s.keyURL) == bytes)
    }

    /// V5: a symbolic link at the key path is `installKeyPathOccupied`, even when it
    /// points at a valid key. The link and its target are untouched.
    @Test("V5 symlink to a valid key elsewhere: installKeyPathOccupied 'symbolic link'; link and target untouched")
    func symlinkNotFollowed() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey()
        let target = s.root.appendingPathComponent("elsewhere-key")
        try key.write(to: target)
        try FileManager.default.createSymbolicLink(at: s.keyURL, withDestinationURL: target)

        #expect(throws: MigrationError.installKeyPathOccupied(
            path: s.keyURL.path, kind: "symbolic link")) {
            try Migrator.readInstallKey(inDirectory: s.keyDir)
        }
        #expect(entryFileType(s.keyURL) == S_IFLNK)
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: s.keyURL.path) == target.path)
        #expect(try Data(contentsOf: target) == key)
    }

    /// V6: a directory at the key path is `installKeyPathOccupied`, and is left intact.
    @Test("V6 directory at the key path: installKeyPathOccupied 'directory'; left intact")
    func directoryAtKeyPath() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try KeyPathOccupant.directory.plant(in: s)

        #expect(throws: MigrationError.installKeyPathOccupied(
            path: s.keyURL.path, kind: "directory")) {
            try Migrator.readInstallKey(inDirectory: s.keyDir)
        }
        try KeyPathOccupant.directory.assertIntact(in: s, target: nil)
    }

    /// V7: a good key with no backup record returns the key, and the read writes no
    /// record and creates no backup folder. The premise is a second scratch in the
    /// same state, where loadInstallKey does write the record.
    @Test("V7 good key, no backup record: returns the key; tree unchanged, no record or backup folder")
    func goodKeyWithoutRecordWritesNothing() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey()
        try key.write(to: s.keyURL)
        let before = try treeListing(s.root)

        let returned = try Migrator.readInstallKey(inDirectory: s.keyDir)

        #expect(returned == key)
        #expect(try treeListing(s.root) == before, "a read writes no record and creates no backup folder")
        #expect(!entryExists(s.backupFolder))

        // Premise: loadInstallKey on the same state does write the record.
        let twin = try CustodyScratch(); defer { twin.cleanUp() }
        try key.write(to: twin.keyURL)
        _ = try Migrator.loadInstallKey(inDirectory: twin.keyDir, backup: twin.backup)
        #expect(entryExists(twin.recordURL), "premise: loadInstallKey writes the record in this state")
    }

    /// V8: a good key whose backup record holds another key returns the key file's
    /// key, and the read leaves the record as it was. The premise is a second scratch
    /// in the same state, where loadInstallKey throws installKeyBackupMismatch.
    @Test("V8 good key, record holds another key: returns the key file's key; record unchanged")
    func mismatchedRecordIgnored() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey(), other = randomKey()
        try key.write(to: s.keyURL)
        try s.writeRecord(other)
        let recordBefore = try Data(contentsOf: s.recordURL)

        let returned = try Migrator.readInstallKey(inDirectory: s.keyDir)

        #expect(returned == key)
        #expect(try Data(contentsOf: s.recordURL) == recordBefore)
        #expect(try Data(contentsOf: s.keyURL) == key)

        // Premise: loadInstallKey refuses this same state.
        let twin = try CustodyScratch(); defer { twin.cleanUp() }
        try key.write(to: twin.keyURL)
        try twin.writeRecord(other)
        #expect(throws: MigrationError.installKeyBackupMismatch(
            path: twin.keyURL.path, backup: twin.recordURL.path)) {
            try Migrator.loadInstallKey(inDirectory: twin.keyDir, backup: twin.backup)
        }
    }

    /// V9: a key path whose parent cannot be searched (mode 000) cannot be inspected:
    /// `installKeyUnavailable` with an `inspect:` detail. The parent is restored before
    /// cleanup, so cleanup can list it.
    @Test("V9 parent of the key path mode 000: installKeyUnavailable 'inspect: ...'",
          .enabled(if: notRoot, rootReason))
    func uninspectableKeyPath() throws {
        let s = try CustodyScratch()
        defer { _ = chmod(s.keyDir.path, 0o700); s.cleanUp() }
        let bytes = randomKey()
        try bytes.write(to: s.keyURL)
        #expect(chmod(s.keyDir.path, 0o000) == 0)

        let thrown = #expect(throws: MigrationError.self) {
            try Migrator.readInstallKey(inDirectory: s.keyDir)
        }
        let error = try #require(thrown)
        guard case let .installKeyUnavailable(path, detail) = error else {
            Issue.record("expected installKeyUnavailable, got \(String(describing: error))")
            return
        }
        #expect(path == s.keyURL.path)
        #expect(detail.hasPrefix("inspect: "))
        #expect(mode(s.keyDir) == 0o000)
        #expect(chmod(s.keyDir.path, 0o700) == 0)
        #expect(try Data(contentsOf: s.keyURL) == bytes)
    }
}

#endif
