// CreateInstallKeyEncryptedEstateTests+OtherRefusals.swift
//
// createInstallKey over an encrypted estate (R-78): an existing key file or record
// keeps its own error, and a key directory or manifest that cannot be read refuses as
// installKeyUnavailable.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]CreateInstallKeyEncryptedEstateTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// The `installKeyUnavailable` detail a create in `s` throws, after checking
/// that it names the key directory and that nothing was written.
private func unavailableDetail(_ s: CustodyScratch) -> String? {
    let error = #expect(throws: MigrationError.self) {
        try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
    }
    guard case let .installKeyUnavailable(path, detail) = error else {
        Issue.record("expected installKeyUnavailable, got \(String(describing: error))")
        return nil
    }
    #expect(path == s.keyDir.path)
    assertNothingWritten(s)
    return detail
}

extension CreateInstallKeyEncryptedEstateTests {

    /// An existing key file keeps its own error over an encrypted estate: the
    /// key path is checked first (step 1).
    @Test("R-78: a key file over an encrypted estate keeps installKeyExists naming the key")
    func keyFileKeepsItsError() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey()
        try key.write(to: s.keyURL)
        try plant(manifest("encrypted"), "estate.json", in: s)
        try plant(ciphertextBytes(), "estate.sqlite", in: s)

        #expect(throws: MigrationError.installKeyExists(path: s.keyURL.path)) {
            try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(try Data(contentsOf: s.keyURL) == key)
        #expect(!entryExists(s.backupFolder))
    }

    /// An existing backup record keeps its own error over an encrypted estate:
    /// the record is checked before the scan (step 2).
    @Test("R-78: a backup record over an encrypted estate keeps installKeyExists naming the record")
    func recordKeepsItsError() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try s.writeRecord(randomKey())
        let recordBefore = try Data(contentsOf: s.recordURL)
        try plant(ciphertextBytes(), "estate.sqlite", in: s)

        #expect(throws: MigrationError.installKeyExists(path: s.recordURL.path)) {
            try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(!entryExists(s.keyURL))
        #expect(try Data(contentsOf: s.recordURL) == recordBefore)
    }

    /// A key directory that cannot be listed refuses naming the directory. Mode
    /// 0o300 keeps search permission, so the key-path lstat still answers ENOENT
    /// and only the listing fails. Root ignores mode bits, so it is skipped there.
    @Test("R-78: an unlistable key directory refuses with installKeyUnavailable; nothing is written",
          .enabled(if: notRoot, rootReason))
    func unlistableDirectoryRefuses() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        #expect(chmod(s.keyDir.path, 0o300) == 0)
        // Restore before cleanUp runs (defers run in reverse), so the tree can be removed.
        defer { _ = chmod(s.keyDir.path, 0o700) }

        let detail = unavailableDetail(s)
        #expect(detail?.hasPrefix("list the key directory: ") == true, "\(String(describing: detail))")
    }

    /// A manifest that cannot be read is not taken as "not encrypted": a link
    /// (never followed), a directory, a file over 65536 bytes, and (not as root)
    /// an unreadable file each refuse as `installKeyUnavailable`.
    @Test("R-78: a manifest that is a link, a directory or oversize refuses as unavailable")
    func unreadableManifestRefuses() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let target = s.root.appendingPathComponent("elsewhere.json")
        try manifest("encrypted").write(to: target)
        try FileManager.default.createSymbolicLink(
            at: s.keyDir.appendingPathComponent("estate.json"), withDestinationURL: target)
        #expect(unavailableDetail(s) == "estate.json is not a regular file (links are not followed)")

        let d = try CustodyScratch(); defer { d.cleanUp() }
        try FileManager.default.createDirectory(
            at: d.keyDir.appendingPathComponent("estate.json", isDirectory: true),
            withIntermediateDirectories: false)
        #expect(unavailableDetail(d) == "estate.json is not a regular file (links are not followed)")

        let l = try CustodyScratch(); defer { l.cleanUp() }
        try plant(Data(repeating: 0x20, count: 65_537), "estate.json", in: l)
        #expect(unavailableDetail(l)
            == "estate.json is 65537 bytes, more than the 65536 an estate manifest may hold")
    }

    @Test("R-78: an unreadable manifest refuses as unavailable", .enabled(if: notRoot, rootReason))
    func unreadableModeManifestRefuses() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let path = s.keyDir.appendingPathComponent("estate.json")
        try manifest("encrypted").write(to: path)
        #expect(chmod(path.path, 0o000) == 0)
        defer { _ = chmod(path.path, 0o600) }
        #expect(unavailableDetail(s) == "read estate.json: Permission denied (os error 13)")
    }

    /// SQLite 3.39 and 3.53 were measured to disagree on three kinds of
    /// manifest: one whose member name holds an escape
    /// sequence (`{"\u0065ncryption":"encrypted"}`), one nested deeper than
    /// 1000 levels, and one whose string holds the escape `\u0000`: 3.39 stops
    /// decoding that string there and reads it as encrypted, while 3.53 keeps the
    /// NUL. Each refuses as `installKeyUnavailable` before SQLite reads them, in
    /// both ports, and nothing is written, so the result does not depend on the
    /// SQLite release linked.
    @Test("R-78: a manifest the SQLite versions read differently refuses as unavailable", arguments: [
        (#"{"\u0065ncryption":"encrypted"}"#,
         "check estate.json: a member name holds an escape sequence"),
        (#"{"n\u0061me" : "x", "encryption":"plaintext"}"#,
         "check estate.json: a member name holds an escape sequence"),
        (nestedArrays(1001), "check estate.json: the JSON nests deeper than 1000 levels"),
        (#"{"encryption":"encrypted","x":"# + nestedArrays(1100) + "}",
         "check estate.json: the JSON nests deeper than 1000 levels"),
        (#"{"encryption":"encrypted\u0000"}"#,
         #"check estate.json: a string holds the escape \u0000"#),
        (#"{"encryption":"encrypted\u0000x"}"#,
         #"check estate.json: a string holds the escape \u0000"#),
    ] as [(String, String)])
    func divergentManifestRefuses(_ text: String, _ expected: String) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(Data(text.utf8), "estate.json", in: s)
        #expect(unavailableDetail(s) == expected)
    }
}

#endif
