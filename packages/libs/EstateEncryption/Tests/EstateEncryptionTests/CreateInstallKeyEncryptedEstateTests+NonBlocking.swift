// CreateInstallKeyEncryptedEstateTests+NonBlocking.swift
//
// createInstallKey over an encrypted estate (R-78): the entries that do not block the
// first key, so the create succeeds and leaves them as found.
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

/// A create that must succeed made a 32-byte key file and its backup record.
private func expectKeyCreated(_ s: CustodyScratch) throws {
    let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
    #expect(key.count == 32)
    #expect(try Data(contentsOf: s.keyURL) == key)
    #expect(try Data(contentsOf: s.recordURL).prefix(32) == key)
}

extension CreateInstallKeyEncryptedEstateTests {

    /// A link named `x.sqlite` to a plaintext database does not block: the
    /// classifier reads the SQLite magic through the link, so the first key is
    /// created and the link and its target are left as they were.
    @Test("R-78: a link named x.sqlite to a plaintext database does not block")
    func linkToPlaintextDatabaseDoesNotBlock() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(plaintextBytes(), "plain.bin", in: s)
        try plantLink(named: "x.sqlite", to: "plain.bin", in: s)

        try expectKeyCreated(s)
        #expect(try linkDestination(s, "x.sqlite")
            == s.keyDir.appendingPathComponent("plain.bin").path)
        #expect(try Data(contentsOf: s.keyDir.appendingPathComponent("plain.bin")) == plaintextBytes(),
                "the target is left as found")
    }

    /// GeniusLocusKit's geometry-normalization sibling is an unkeyed plaintext
    /// copy, not an encrypted estate's store. It is not a candidate, so
    /// ciphertext bytes under its name do not block the first key.
    @Test("R-78: a ciphertext <stem>.geo_normalize_tmp.sqlite3 does not block")
    func geoNormalizeSiblingDoesNotBlock() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(ciphertextBytes(), "estate.geo_normalize_tmp.sqlite3", in: s)

        try expectKeyCreated(s)
        #expect(try Data(contentsOf: s.keyDir.appendingPathComponent("estate.geo_normalize_tmp.sqlite3")) == ciphertextBytes())
    }

    /// Only a name ending `.sqlite` is an estate database candidate. No library
    /// writes ciphertext under `.sqlite3` or `.db`, and `Thumbs.db` is not an
    /// estate, so ciphertext bytes under these names do not block.
    @Test("R-78: ciphertext under .sqlite3, .db or Thumbs.db does not block", arguments: [
        "x.sqlite3", "a.db", "Thumbs.db",
    ])
    func ciphertextNonSqliteNamesDoNotBlock(_ name: String) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(ciphertextBytes(), name, in: s)

        try expectKeyCreated(s)
        #expect(try Data(contentsOf: s.keyDir.appendingPathComponent(name)) == ciphertextBytes())
    }

    /// The encryption staging copy is `<estate>.sqlite.encrypting`. It does not
    /// end `.sqlite`, so a stale one holding ciphertext does not block the first
    /// key, and nothing else is written beside it.
    @Test("R-78: a stale estate.sqlite.encrypting with ciphertext bytes does not block")
    func staleEncryptingStagingDoesNotBlock() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(ciphertextBytes(), "estate.sqlite.encrypting", in: s)

        try expectKeyCreated(s)
        #expect(try Data(contentsOf: s.keyDir.appendingPathComponent("estate.sqlite.encrypting")) == ciphertextBytes())
    }

    /// Entries that are neither a manifest nor an estate database never block,
    /// whatever their bytes: `.DS_Store`, a README, a non-SQLite `a.db`,
    /// `Thumbs.db`, a `-journal` name, an orphaned `estate.sqlite-wal`, and a
    /// subdirectory.
    @Test("R-78: stray entries holding non-SQLite bytes do not block")
    func strayEntriesDoNotBlock() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        for name in [".DS_Store", "README.md", "a.db", "Thumbs.db", "notes-journal", "estate.sqlite-wal"] {
            try plant(ciphertextBytes(), name, in: s)
        }
        try FileManager.default.createDirectory(
            at: s.keyDir.appendingPathComponent("archive", isDirectory: true),
            withIntermediateDirectories: false)

        try expectKeyCreated(s)
        #expect(try Data(contentsOf: s.keyDir.appendingPathComponent("a.db")) == ciphertextBytes())
    }

    /// Sibling files that are not estate stores never block, whatever their
    /// bytes: a vector index and its temporary, a process id, a drain lease, a
    /// sidelined pre-encryption original, a marker, a Finder file, READMEs, and
    /// the page-key sibling `estate.db.key`. Pinned so that the candidate rule
    /// stays narrow.
    @Test("R-78: non-store siblings holding ciphertext bytes do not block")
    func nonStoreSiblingsDoNotBlock() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let names = ["estate.vectors.vec", "estate.vectors.vec.tmp", "estate.pid",
                     "encode.drain.lease", "estate.sqlite.pre-encryption", "no-encrypt",
                     ".DS_Store", "README", "README.md", "estate.db.key"]
        for name in names {
            try plant(ciphertextBytes(), name, in: s)
        }

        try expectKeyCreated(s)
        for name in names {
            #expect(try Data(contentsOf: s.keyDir.appendingPathComponent(name)) == ciphertextBytes(),
                    "\(name) is left as found")
        }
    }

    /// A plaintext estate (manifest `plaintext`, database with the SQLite
    /// magic, a live `-wal` of non-SQLite bytes beside it) does not block.
    @Test("R-78: a plaintext estate with a non-magic -wal does not block")
    func plaintextEstateDoesNotBlock() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(manifest("plaintext"), "estate.json", in: s)
        try plant(plaintextBytes(), "estate.sqlite", in: s)
        try plant(ciphertextBytes(), "estate.sqlite-wal", in: s)

        try expectKeyCreated(s)
        #expect(try Data(contentsOf: s.keyDir.appendingPathComponent("estate.sqlite")) == plaintextBytes())
    }

    /// A zero-length estate database is empty, not encrypted. A directory named
    /// like a database reads `.absent` and does not block.
    @Test("R-78: an empty estate.sqlite and a directory named old.sqlite do not block")
    func emptyDatabaseDoesNotBlock() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(Data(), "estate.sqlite", in: s)
        try FileManager.default.createDirectory(
            at: s.keyDir.appendingPathComponent("old.sqlite", isDirectory: true),
            withIntermediateDirectories: false)

        try expectKeyCreated(s)
    }

    @Test("R-78: an empty directory creates the key")
    func emptyDirectoryCreates() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try expectKeyCreated(s)
    }

    /// A key directory that does not exist holds nothing, so create makes the
    /// directory and the key as before.
    @Test("R-78: an absent key directory is created and keyed as before")
    func absentDirectoryCreates() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let absent = s.root.appendingPathComponent("not-yet", isDirectory: true)
        let keyURL = Migrator.installKeyURL(inDirectory: absent)
        let recordURL = s.backupFolder.appendingPathComponent(
            Migrator.installKeyBackupRecordName(forDirectory: absent))

        let key = try Migrator.createInstallKey(inDirectory: absent, backup: s.backup)

        #expect(key.count == 32)
        #expect(try Data(contentsOf: keyURL) == key)
        #expect(entryExists(recordURL))
    }

    /// An estate in a subdirectory does not block: its key is the `db.key`
    /// beside its own database, so the scan does not descend.
    @Test("R-78: an encrypted estate in a subdirectory does not block")
    func subdirectoryEstateDoesNotBlock() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let estate = s.keyDir.appendingPathComponent("default", isDirectory: true)
        try FileManager.default.createDirectory(at: estate, withIntermediateDirectories: false)
        try manifest("encrypted").write(to: estate.appendingPathComponent("estate.json"))
        try ciphertextBytes().write(to: estate.appendingPathComponent("estate.sqlite"))

        try expectKeyCreated(s)
    }
}

#endif
