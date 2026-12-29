// InstallKeyParityTests.swift
//
// Install key custody edge cases kept in parity with the Rust port (P-1).
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]InstallKeyParityTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).
// Record-content path /somewhere/else is a value only.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// The `installKeyUnavailable` detail for a backup location that is not a directory.
private func notADirectoryDetail(_ folder: URL) -> String {
    "the key backup location is not a directory (links are not followed); move it aside, "
        + "or replace it with a folder only you can reach (`chmod 700 \(folder.path)`), "
        + "and start again"
}

@Suite("Install key custody: port parity edge cases")
struct InstallKeyParityTests {

    @Test("backup location that is a link or a file: loud on load (key absent) and create",
          arguments: ["link", "file"])
    func backupLocationNotADirectory(_ occupant: String) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        if occupant == "link" {
            // A link to a good 0700 folder is still refused: never followed.
            let real = s.root.appendingPathComponent("real-backup", isDirectory: true)
            try FileManager.default.createDirectory(at: real, withIntermediateDirectories: false)
            #expect(chmod(real.path, 0o700) == 0)
            try FileManager.default.createSymbolicLink(at: s.backupFolder, withDestinationURL: real)
        } else {
            try Data("not a folder".utf8).write(to: s.backupFolder)
        }
        let expected = MigrationError.installKeyUnavailable(
            path: s.backupFolder.path, detail: notADirectoryDetail(s.backupFolder))
        // The key is absent, so the folder check must win over unrecoverable.
        #expect(throws: expected) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(throws: expected) {
            try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(!entryExists(s.keyURL))
    }

    @Test("loose backup folder wins over unrecoverable when the key is missing; the error names the folder and its chmod fix")
    func looseFolderNoKey() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try FileManager.default.createDirectory(at: s.backupFolder, withIntermediateDirectories: false)
        #expect(chmod(s.backupFolder.path, 0o750) == 0)
        #expect(throws: MigrationError.installKeyUnavailable(
            path: s.backupFolder.path,
            detail: "the key backup folder has mode 750 and other users can reach it; "
                + "run `chmod 700 \(s.backupFolder.path)` and start again")) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
    }

    @Test("record that cannot be inspected: unrecoverable without a key, unavailable with one",
          .enabled(if: notRoot, rootReason))
    func uninspectableRecord() throws {
        let s = try CustodyScratch()
        defer { _ = chmod(s.backupFolder.path, 0o700); s.cleanUp() }
        try FileManager.default.createDirectory(at: s.backupFolder, withIntermediateDirectories: false)
        // 0o000 passes the group/other check but denies the lstat of the record.
        #expect(chmod(s.backupFolder.path, 0o000) == 0)

        let absent = #expect(throws: MigrationError.self) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        guard case let .installKeyUnrecoverable(_, backup, detail) = absent else {
            Issue.record("expected installKeyUnrecoverable, got \(String(describing: absent))")
            return
        }
        #expect(backup == s.recordURL.path)
        // Shape: "<key-file detail>; <backup detail>".
        #expect(detail.hasPrefix("the key file is absent; "))

        try randomKey().write(to: s.keyURL)
        let good = #expect(throws: MigrationError.self) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        guard case let .installKeyUnavailable(path, _) = good else {
            Issue.record("expected installKeyUnavailable, got \(String(describing: good))")
            return
        }
        #expect(path == s.recordURL.path)
    }

    @Test("good key + another directory's record: unavailable naming the record, never overwritten")
    func goodKeyForeignRecord() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try s.writeRecord(randomKey(), forPath: "/somewhere/else")
        let before = try Data(contentsOf: s.recordURL)
        try randomKey().write(to: s.keyURL)

        let error = #expect(throws: MigrationError.self) {
            try Migrator.loadInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        guard case let .installKeyUnavailable(path, detail) = error else {
            Issue.record("expected installKeyUnavailable, got \(String(describing: error))")
            return
        }
        #expect(path == s.recordURL.path)
        #expect(detail.contains("another directory"))
        #expect(try Data(contentsOf: s.recordURL) == before)
    }

    @Test("LoadedInstallKey never shows its key bytes in description, debug or dump")
    func loadedKeyRedacted() {
        let loaded = Migrator.LoadedInstallKey(key: Data(repeating: 0xA5, count: 32), source: .keyFile)
        var dumped = ""
        dump(loaded, to: &dumped)
        for text in ["\(loaded)", String(describing: loaded), String(reflecting: loaded), dumped] {
            #expect(!text.contains("165"), "\(text)")
            #expect(!text.lowercased().contains("a5"), "\(text)")
            #expect(text.contains("32 bytes redacted"), "\(text)")
        }
        #expect(loaded.description == "LoadedInstallKey(key: <32 bytes redacted>, source: keyFile)")
    }
}

#endif
