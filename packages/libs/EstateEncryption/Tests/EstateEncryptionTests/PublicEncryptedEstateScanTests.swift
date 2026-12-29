// PublicEncryptedEstateScanTests.swift
//
// The R-78 encrypted-estate directory scan, `EstateEncryptionMigrator.encryptedEstate(in:)`,
// checked through its public name. The file imports the module plainly (no
// `@testable`), so it proves the scan is public API and compiled in the default
// lane, not only in the MOOTX01_HARNESS_KEYFILE lane.
//
// Vectors V1 to V12 are the cross-port contract, identical in the Swift port and
// the Rust port (`estate_encryption::encrypted_estate_in`). Each test builds one
// directory from the fixtures below and asserts the name the scan returns or the
// error it throws. A candidate blocks only by its bytes (ciphertext) or by its
// manifest (`"encryption":"encrypted"`). The name decides only which entries are
// candidates.
//
// Fixtures (contract):
//   CIPHERTEXT: 32 bytes, non-zero, no SQLite magic.
//   PLAINTEXT:  the 16-byte magic "SQLite format 3\0", then zero padding to 4096 bytes.
//   EMPTY:      a zero-length regular file.
//
// Runs in the default lane:
//
//   make test-one DIR=packages/libs/EstateEncryption
//
// Every test works in a fresh temporary directory and removes it on exit.

import Foundation
import Testing
import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// chmod 000 does not stop root from listing a directory, so V12 is void under
/// euid 0. It is skipped there with this reason, following the key-custody tests'
/// `rootReason` (EstateEncryptionTestSupport), which this private copy shadows.
private let notRootEUID = geteuid() != 0
private let rootReason: Comment = "chmod 000 does not deny listing to root (euid 0)"

/// CIPHERTEXT of the contract: 32 bytes of 0xA5. Non-zero, and the first 16 bytes
/// are not the SQLite magic, so the classifier reads it as ciphertext.
private let ciphertext = Data(repeating: 0xA5, count: 32)

/// PLAINTEXT of the contract: the 16-byte SQLite magic `SQLite format 3\0`, then
/// zero padding to 4096 bytes. The classifier reads only the header, so the
/// padding gives the file a realistic shape without affecting the answer.
private let plaintext: Data = {
    var bytes = Data("SQLite format 3".utf8) + Data([0x00])
    bytes.append(Data(repeating: 0, count: 4096 - bytes.count))
    return bytes
}()

/// The manifest bytes the scan reads, with `"encryption"` set to `value`.
private func manifest(_ value: String) -> Data {
    Data("{\"encryption\":\"\(value)\"}".utf8)
}

@Suite("Public encrypted-estate scan (R-78, contract V1 to V12)")
struct PublicEncryptedEstateScanTests {

    /// V1: a fresh empty directory holds no estate, so the scan returns nil.
    @Test("V1: a fresh empty directory holds no estate")
    func v01FreshEmptyDirectoryHoldsNoEstate() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }

        #expect(try Migrator.encryptedEstate(in: dir) == nil)
    }

    /// V2: a 32-byte `db.key` and an unrelated note hold no estate. Neither name
    /// is a candidate, so the key file is never read as an estate.
    @Test("V2: db.key and notes.txt hold no estate")
    func v02KeyFileAndNotesHoldNoEstate() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(Data(repeating: 0x42, count: 32), "db.key", in: dir)
        try plant(Data("notes".utf8), "notes.txt", in: dir)

        #expect(try Migrator.encryptedEstate(in: dir) == nil)
    }

    /// V3: a manifest recording `"encryption": "encrypted"` blocks on its own,
    /// with no database beside it, and the scan names `estate.json`.
    @Test("V3: a manifest recording encrypted is named")
    func v03EncryptedManifestIsNamed() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(manifest("encrypted"), "estate.json", in: dir)

        #expect(try Migrator.encryptedEstate(in: dir) == "estate.json")
    }

    /// V4: a manifest recording `"encryption": "plaintext"` does not block.
    @Test("V4: a manifest recording plaintext does not block")
    func v04PlaintextManifestDoesNotBlock() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(manifest("plaintext"), "estate.json", in: dir)

        #expect(try Migrator.encryptedEstate(in: dir) == nil)
    }

    /// V5: a `.sqlite` entry whose bytes classify ciphertext blocks, and the scan
    /// names `estate.sqlite`. This is the database-side block with no manifest.
    @Test("V5: a ciphertext estate.sqlite is named")
    func v05CiphertextSqliteIsNamed() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(ciphertext, "estate.sqlite", in: dir)

        #expect(try Migrator.encryptedEstate(in: dir) == "estate.sqlite")
    }

    /// V6: a `.sqlite` entry holding the SQLite magic is plaintext, so it does not
    /// block. The bytes decide, not the name.
    @Test("V6: a plaintext estate.sqlite does not block")
    func v06PlaintextSqliteDoesNotBlock() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(plaintext, "estate.sqlite", in: dir)

        #expect(try Migrator.encryptedEstate(in: dir) == nil)
    }

    /// V7: a zero-length `.sqlite` entry classifies empty, not ciphertext, so it
    /// does not block.
    @Test("V7: a zero-length estate.sqlite does not block")
    func v07EmptySqliteDoesNotBlock() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(Data(), "estate.sqlite", in: dir)

        #expect(try Migrator.encryptedEstate(in: dir) == nil)
    }

    /// V8, one name at a time: ciphertext under a name that is not a `.sqlite`
    /// candidate does not block. Each argument runs in its own fresh directory.
    /// `.sqlite3` and `.db` are not candidates, and `.sqlite.encrypting` is the
    /// staging copy, which does not end in `.sqlite`.
    @Test("V8: ciphertext under a non-candidate name alone does not block",
          arguments: ["estate.sqlite3", "estate.db", "estate.sqlite.encrypting"])
    func v08CiphertextUnderNonCandidateNameAloneDoesNotBlock(_ name: String) throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(ciphertext, name, in: dir)

        #expect(try Migrator.encryptedEstate(in: dir) == nil)
    }

    /// V8, all together: the three non-candidate ciphertext names side by side in
    /// one directory still do not block. None of them is a candidate, so the
    /// combination cannot block either.
    @Test("V8: ciphertext under all three non-candidate names together does not block")
    func v08AllNonCandidateCiphertextTogetherDoesNotBlock() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(ciphertext, "estate.sqlite3", in: dir)
        try plant(ciphertext, "estate.db", in: dir)
        try plant(ciphertext, "estate.sqlite.encrypting", in: dir)

        #expect(try Migrator.encryptedEstate(in: dir) == nil)
    }

    /// V9: among several blocking candidates the scan names the lowest by raw name
    /// bytes. `a.sqlite` is plaintext and does not block, so the lowest blocking
    /// name is `b.sqlite`, which sorts before `c.sqlite`.
    @Test("V9: the lowest blocking .sqlite by name bytes is named")
    func v09LowestBlockingSqliteByBytesIsNamed() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(plaintext, "a.sqlite", in: dir)
        try plant(ciphertext, "c.sqlite", in: dir)
        try plant(ciphertext, "b.sqlite", in: dir)

        #expect(try Migrator.encryptedEstate(in: dir) == "b.sqlite")
    }

    /// V10: when the manifest and a ciphertext database both block, the lowest name
    /// by bytes wins. `estate.json` sorts before `estate.sqlite` because `j` (0x6A)
    /// is below `s` (0x73), so the manifest is the entry named.
    @Test("V10: estate.json and a ciphertext estate.sqlite both block; estate.json is named")
    func v10ManifestSortsBeforeDatabaseByBytes() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(manifest("encrypted"), "estate.json", in: dir)
        try plant(ciphertext, "estate.sqlite", in: dir)

        #expect(try Migrator.encryptedEstate(in: dir) == "estate.json")
    }

    /// V11: a path that does not exist holds no estate. The listing reports ENOENT,
    /// which the scan treats as nil rather than as an error.
    @Test("V11: a path that does not exist holds no estate")
    func v11MissingPathHoldsNoEstate() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let absent = dir.appendingPathComponent("absent", isDirectory: true)

        #expect(try Migrator.encryptedEstate(in: absent) == nil)
    }

    /// V12: a directory that exists but cannot be listed (mode 0o000) throws
    /// `installKeyUnavailable`. The path is the directory exactly as passed, and the
    /// detail starts with "list the key directory: ". The scan never proceeds on a
    /// directory it could not read, so a create cannot go ahead blind.
    @Test("V12: an unlistable directory throws installKeyUnavailable",
          .enabled(if: notRootEUID, rootReason))
    func v12UnlistableDirectoryThrowsInstallKeyUnavailable() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        #expect(chmod(dir.path, 0o000) == 0)
        // Registered after the cleanup above, so it runs first: owner access is
        // restored before the tree is deleted.
        defer { _ = chmod(dir.path, 0o700) }

        let error = #expect(throws: MigrationError.self) {
            try Migrator.encryptedEstate(in: dir)
        }
        guard case let .installKeyUnavailable(path, detail) = error else {
            Issue.record("expected installKeyUnavailable, got \(String(describing: error))")
            return
        }
        #expect(path == dir.path)
        #expect(detail.hasPrefix("list the key directory: "))
    }
}
