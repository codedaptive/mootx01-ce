// InstallKeyTextTests.swift
//
// Always-compiled install-key tests: the R-12 error descriptions, the key
// URL, and the FNV-1a-64 backup record naming. These run in the default lane
// (no MOOTX01_HARNESS_KEYFILE), so they must not touch any fenced symbol.
// The key-file custody itself is tested in the suites that use CustodyScratch
// (CreateInstallKeyTests, LoadInstallKeyTests and the others), which only compile in the flagged lane.

import Foundation
import Testing
@testable import EstateEncryption

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("Install key: error text, key URL, record naming")
struct InstallKeyTextTests {

    // MARK: Error descriptions

    @Test("installKeyUnrecoverable is the R-12 K-7 fix-it text, byte for byte")
    func unrecoverableFixIt() {
        let error = MigrationError.installKeyUnrecoverable(
            path: "/estates/db.key",
            backup: "/home/u/.mootx01-key-backup/0dbd0cd0df43b013",
            detail: "the key file is absent; the backup record is absent")
        // The fixed K-7 wording, byte for byte, for these fields.
        let expected =
            "the estate key at /estates/db.key cannot be read and no usable backup was "
            + "found at /home/u/.mootx01-key-backup/0dbd0cd0df43b013 "
            + "(the key file is absent; the backup record is absent). MOOTx01 will not make a new key: "
            + "a new key cannot open estates encrypted with the old one. Restore "
            + "db.key (32 bytes, owner-only) to /estates/db.key from your own copy, "
            + "or restore the backup to /home/u/.mootx01-key-backup/0dbd0cd0df43b013, "
            + "then start again."
        #expect(error.description == expected)
        #expect(error.description.contains("/estates/db.key"))
        #expect(error.description.contains("/home/u/.mootx01-key-backup/0dbd0cd0df43b013"))
        #expect(error.description.contains("will not make a new key"))
    }

    // P-1: each literal below is pinned character for character.

    @Test("installKeyPathOccupied renders the full message")
    func occupiedLiteral() {
        let text = MigrationError.installKeyPathOccupied(
            path: "/k/db.key", kind: "directory").description
        #expect(text == "install key path /k/db.key is occupied (directory), not a key file. MOOTx01 never deletes, replaces or follows what is there: move it aside, then start again.")
    }

    @Test("installKeyBackupMismatch renders the full message")
    func mismatchLiteral() {
        let text = MigrationError.installKeyBackupMismatch(
            path: "/k/db.key", backup: "/b/0dbd0cd0df43b013").description
        #expect(text == "the install key at /k/db.key differs from its backup at /b/0dbd0cd0df43b013; nothing was changed. Keep the copy that opens your estates, move the other aside, then start again.")
    }

    @Test("installKeyUnrecoverable renders the full message")
    func unrecoverableLiteral() {
        let text = MigrationError.installKeyUnrecoverable(
            path: "/k/db.key", backup: "/b/0dbd0cd0df43b013", detail: "d").description
        #expect(text == "the estate key at /k/db.key cannot be read and no usable backup was found at /b/0dbd0cd0df43b013 (d). MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. Restore db.key (32 bytes, owner-only) to /k/db.key from your own copy, or restore the backup to /b/0dbd0cd0df43b013, then start again.")
    }

    @Test("installKeyExists renders the full message")
    func existsLiteral() {
        let text = MigrationError.installKeyExists(path: "/k/db.key").description
        #expect(text == "an install key already exists at /k/db.key; MOOTx01 never replaces an existing key")
    }

    @Test("installKeyDirectoryInUse renders the full message")
    func directoryInUseLiteral() {
        let text = MigrationError.installKeyDirectoryInUse(
            path: "/estates/db.key", entry: "estate.sqlite-wal").description
        #expect(text == "install key at /estates/db.key was not removed: its directory still holds estate.sqlite-wal. Nothing was changed. Remove the estate's files first, then remove the key.")
    }

    @Test("installKeyMissingForEncryptedEstate renders the R-78 message on one line, byte for byte")
    func missingForEncryptedEstateLiteral() {
        let text = MigrationError.installKeyMissingForEncryptedEstate(
            path: "/estates/db.key",
            backup: "/home/u/.mootx01-key-backup/0dbd0cd0df43b013",
            estate: "estate.sqlite").description
        #expect(text == "the estate key at /estates/db.key and its backup at /home/u/.mootx01-key-backup/0dbd0cd0df43b013 are both missing, and estate.sqlite in the same directory is an encrypted estate. MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. Nothing was written. Restore db.key (32 bytes, owner-only) to /estates/db.key from your own copy, or restore the backup to /home/u/.mootx01-key-backup/0dbd0cd0df43b013, then start again.")
        #expect(!text.contains("\n"))
    }

    @Test("the new cases are Equatable on every field")
    func equatable() {
        #expect(MigrationError.installKeyMissingForEncryptedEstate(path: "a", backup: "b", estate: "c")
            == .installKeyMissingForEncryptedEstate(path: "a", backup: "b", estate: "c"))
        #expect(MigrationError.installKeyMissingForEncryptedEstate(path: "a", backup: "b", estate: "c")
            != .installKeyMissingForEncryptedEstate(path: "a", backup: "b", estate: "d"))
        #expect(MigrationError.installKeyExists(path: "a") == .installKeyExists(path: "a"))
        #expect(MigrationError.installKeyExists(path: "a") != .installKeyExists(path: "b"))
        #expect(MigrationError.installKeyPathOccupied(path: "a", kind: "directory")
            != .installKeyPathOccupied(path: "a", kind: "other"))
        #expect(MigrationError.installKeyUnrecoverable(path: "a", backup: "b", detail: "c")
            != .installKeyUnrecoverable(path: "a", backup: "b", detail: "d"))
        #expect(MigrationError.installKeyBackupMismatch(path: "a", backup: "b")
            != .installKeyBackupMismatch(path: "a", backup: "c"))
    }

    // MARK: Key URL

    @Test("installKeyURL is db.key beside the databases")
    func keyURL() {
        let url = Migrator.installKeyURL(inDirectory: URL(fileURLWithPath: "/estates"))
        #expect(url.path == "/estates/db.key")
        #expect(Migrator.installKeyFileName == "db.key")
        #expect(Migrator.installKeyByteCount == 32)
    }

    // MARK: FNV-1a-64 record naming

    @Test("FNV-1a-64 known vectors")
    func fnvVectors() {
        // The offset basis itself: the hash of no bytes.
        #expect(Migrator.fnv1a64Hex([UInt8]()) == "cbf29ce484222325")
        // Published FNV-1a-64 vector for "a".
        #expect(Migrator.fnv1a64Hex("a".utf8) == "af63dc4c8601ec8c")
        // The SPEC's vector. Its leading zero also proves the 16-digit padding.
        #expect(Migrator.fnv1a64Hex("/estates".utf8) == "0dbd0cd0df43b013")
    }

    @Test("record name is the FNV of the standardised, unresolved directory path")
    func recordName() {
        #expect(Migrator.installKeyBackupRecordName(
            forDirectory: URL(fileURLWithPath: "/estates")) == "0dbd0cd0df43b013")
        // A trailing slash and a `.` component fold to the same path.
        #expect(Migrator.installKeyBackupRecordName(
            forDirectory: URL(fileURLWithPath: "/estates/", isDirectory: true)) == "0dbd0cd0df43b013")
        #expect(Migrator.installKeyBackupRecordName(
            forDirectory: URL(fileURLWithPath: "/estates/./")) == "0dbd0cd0df43b013")
        // `..` folds textually, links are not resolved, and the result has no trailing separator.
        #expect(Migrator.installKeyBackupRecordName(
            forDirectory: URL(fileURLWithPath: "/estates/")) == "0dbd0cd0df43b013")
        #expect(Migrator.installKeyBackupRecordName(
            forDirectory: URL(fileURLWithPath: "/x/../estates/.")) == "0dbd0cd0df43b013")
        #expect(Migrator.installKeyBackupDirectoryPath(
            URL(fileURLWithPath: "/x/../estates/.")) == "/estates")
    }

    @Test("record name of a nonexistent /private/tmp path matches the hash vector")
    func privateTmpRecordName() {
        // The fold is lexical: whether the directory exists cannot change the name.
        for given in [
            "/private/tmp/nonexistent-ee-install-key-r12/estates",
            "/private/tmp/nonexistent-ee-install-key-r12/./x/../estates/",
        ] {
            #expect(Migrator.installKeyBackupRecordName(
                forDirectory: URL(fileURLWithPath: given)) == "d2bab5cb5443c042", "\(given)")
        }
        #expect(Migrator.installKeyBackupDirectoryPath(
            URL(fileURLWithPath: "/private/tmp/nonexistent-ee-install-key-r12/estates"))
            == "/private/tmp/nonexistent-ee-install-key-r12/estates")
        // `..` at the root stays at the root.
        #expect(Migrator.installKeyBackupDirectoryPath(URL(fileURLWithPath: "/../estates"))
            == "/estates")
    }
}
