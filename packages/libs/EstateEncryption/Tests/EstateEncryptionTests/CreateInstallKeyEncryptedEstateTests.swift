// CreateInstallKeyEncryptedEstateTests.swift
//
// createInstallKey over an encrypted estate (R-78).
//
// Ruling R-78: when db.key and its backup are both
// missing, a new install key is created only if no estate in the key
// directory is encrypted. Two things block: an estate manifest `estate.json`
// that records `"encryption": "encrypted"`, and an estate database (a top-level
// `*.sqlite` entry, matched case-sensitively by bytes) that classifies
// `.ciphertext`. The name decides only which entries are candidates; the bytes
// decide whether a candidate blocks. Every other entry does not block, whatever
// its bytes: `.sqlite3`, `.db`, `<name>.sqlite.encrypting` and the SQLite
// sidecars are not candidates, so ciphertext under those names does not block.
// A symbolic link named `*.sqlite` is a candidate, followed only to classify it:
// a dangling link, a link to a directory and a link to a zero-length file block,
// and a link to a plaintext database does not.
// The Swift vectors apply the same R-78 rules as the Rust port's
// `install_key_tests.rs`. They are not a line-for-line copy of its cases.
//
// This file holds the entries that block the create. The entries that do not
// block are in CreateInstallKeyEncryptedEstateTests+NonBlocking.swift, and the
// refusals that are not R-78 in CreateInstallKeyEncryptedEstateTests+OtherRefusals.swift.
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

/// The R-78 refusal text for `keyPath`, `record` and `estate`, built here from
/// the literal wording so the library's own description is not what checks it.
private func encryptedEstateRefusalText(keyPath: String, record: String, estate: String) -> String {
    "the estate key at \(keyPath) and its backup at \(record) are both missing, and \(estate) "
        + "in the same directory is an encrypted estate. MOOTx01 will not make a new key: a new "
        + "key cannot open estates encrypted with the old one. Nothing was written. Restore db.key "
        + "(32 bytes, owner-only) to \(keyPath) from your own copy, or restore the backup to "
        + "\(record), then start again."
}

/// The R-78 refusal a create in `s` must throw, naming `estate`.
private func expectEncryptedRefusal(_ s: CustodyScratch, estate: String) {
    #expect(throws: MigrationError.installKeyMissingForEncryptedEstate(
        path: s.keyURL.path, backup: s.recordURL.path, estate: estate)) {
        try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
    }
}

@Suite("createInstallKey refuses over an encrypted estate (R-78)")
struct CreateInstallKeyEncryptedEstateTests {

    /// A manifest recording `encrypted` refuses the create with no database
    /// present: the manifest alone is evidence. The error names `estate.json`,
    /// renders the R-78 text verbatim, and nothing is written.
    @Test("R-78: a manifest recording encrypted refuses with the exact text; nothing is written")
    func manifestRecordingEncryptedRefuses() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(manifest("encrypted"), "estate.json", in: s)
        let before = try entryNames(s.keyDir)

        let error = #expect(throws: MigrationError.self) {
            try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        }
        #expect(error == .installKeyMissingForEncryptedEstate(
            path: s.keyURL.path, backup: s.recordURL.path, estate: "estate.json"))
        #expect(error?.description == encryptedEstateRefusalText(
            keyPath: s.keyURL.path, record: s.recordURL.path, estate: "estate.json"))
        #expect(try entryNames(s.keyDir) == before, "the key directory gained no entry")
        assertNothingWritten(s)
    }

    /// An estate database that classifies ciphertext refuses even when the
    /// manifest beside it records `plaintext`: the bytes decide. The manifest
    /// sorts first but does not block, so the database is named.
    @Test("R-78: a ciphertext estate.sqlite refuses beside a plaintext manifest")
    func ciphertextDatabaseRefuses() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(manifest("plaintext"), "estate.json", in: s)
        try plant(ciphertextBytes(), "estate.sqlite", in: s)

        expectEncryptedRefusal(s, estate: "estate.sqlite")
        #expect(try Data(contentsOf: s.keyDir.appendingPathComponent("estate.sqlite")) == ciphertextBytes())
        assertNothingWritten(s)
    }

    /// moot-mgr keeps flat `<uuid>.sqlite` estates with no manifest. Such a
    /// file that classifies ciphertext refuses the create.
    @Test("R-78: a flat <uuid>.sqlite ciphertext estate without a manifest refuses")
    func flatCiphertextEstateRefuses() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let name = "6f1c2a90-3b7e-4d1a-9c55-0e2f8b7a4d10.sqlite"
        try plant(ciphertextBytes(), name, in: s)

        expectEncryptedRefusal(s, estate: name)
        assertNothingWritten(s)
    }

    /// GeniusLocusKit's queue store and CorpusKit's sharded import shard are
    /// `.sqlite` stores in the key directory. Ciphertext under either name refuses
    /// the create and names the file. The file is left as found and nothing is
    /// written. The Rust port pins the same pair in
    /// `create_refuses_over_a_ciphertext_queue_or_import_shard_sqlite_file`.
    @Test("R-78: a ciphertext estate.queue.sqlite or import-shard shard refuses; bytes untouched")
    func queueAndImportShardStoresRefuse() throws {
        for name in ["estate.queue.sqlite", "import-shard-estate-s0.sqlite"] {
            let s = try CustodyScratch(); defer { s.cleanUp() }
            try plant(ciphertextBytes(), name, in: s)

            expectEncryptedRefusal(s, estate: name)
            #expect(try Data(contentsOf: s.keyDir.appendingPathComponent(name)) == ciphertextBytes(),
                    "\(name) is left as found")
            assertNothingWritten(s)
        }
    }

    /// A link named `x.sqlite` is a candidate, and the classifier follows it only
    /// to classify it. A dangling link refuses the first key and names the link.
    /// The link stays a link and nothing is written.
    @Test("R-78: a dangling link named x.sqlite refuses; the link is left as found")
    func danglingLinkNamedSqliteRefuses() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plantLink(named: "x.sqlite", to: "does-not-exist", in: s)

        expectEncryptedRefusal(s, estate: "x.sqlite")
        #expect(try linkDestination(s, "x.sqlite")
            == s.keyDir.appendingPathComponent("does-not-exist").path)
        assertNothingWritten(s)
    }

    /// A link named `x.sqlite` to a directory refuses the first key and names the
    /// link. The link opens, but its descriptor is not a regular file, so it
    /// classifies ciphertext. A real directory with that name is absent and does
    /// not block; the link is the case that does.
    @Test("R-78: a link named x.sqlite to a directory refuses; the directory is left as found")
    func linkToDirectoryNamedSqliteRefuses() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try FileManager.default.createDirectory(
            at: s.keyDir.appendingPathComponent("target-dir"), withIntermediateDirectories: false)
        try plantLink(named: "x.sqlite", to: "target-dir", in: s)

        expectEncryptedRefusal(s, estate: "x.sqlite")
        #expect(try linkDestination(s, "x.sqlite")
            == s.keyDir.appendingPathComponent("target-dir").path)
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: s.keyDir.appendingPathComponent("target-dir").path).isEmpty,
            "the target directory is left as found")
        assertNothingWritten(s)
    }

    /// A link named `x.sqlite` to a zero-length file refuses the first key and
    /// names the link. Empty needs a regular file with one link as seen by lstat,
    /// and a link is never that, so the link classifies ciphertext.
    @Test("R-78: a link named x.sqlite to a zero-length file refuses; the file is left as found")
    func linkToEmptyFileNamedSqliteRefuses() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(Data(), "target.bin", in: s)
        try plantLink(named: "x.sqlite", to: "target.bin", in: s)

        expectEncryptedRefusal(s, estate: "x.sqlite")
        #expect(try linkDestination(s, "x.sqlite")
            == s.keyDir.appendingPathComponent("target.bin").path)
        #expect(try Data(contentsOf: s.keyDir.appendingPathComponent("target.bin")).isEmpty,
                "the target is left empty")
        assertNothingWritten(s)
    }

    /// The entry named is the lowest blocking one by raw name bytes, not the
    /// first the listing returns: `a.sqlite` over `b.sqlite`, and `estate.json`
    /// over `estate.sqlite` when both block.
    @Test("R-78: the refusal names the lowest blocking entry by name bytes")
    func namesTheLowestBlockingEntry() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(ciphertextBytes(), "b.sqlite", in: s)
        try plant(ciphertextBytes(), "a.sqlite", in: s)
        expectEncryptedRefusal(s, estate: "a.sqlite")

        let t = try CustodyScratch(); defer { t.cleanUp() }
        try plant(ciphertextBytes(), "estate.sqlite", in: t)
        try plant(manifest("encrypted"), "estate.json", in: t)
        expectEncryptedRefusal(t, estate: "estate.json")
        assertNothingWritten(t)
    }

    /// A zero-length estate database whose `-wal` holds bytes classifies
    /// ciphertext (R-55). The database is named, never its sidecar.
    @Test("R-78: a zero-length estate.sqlite with a live -wal refuses, naming the database")
    func zeroLengthDatabaseWithWalRefuses() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(Data(), "estate.sqlite", in: s)
        try plant(ciphertextBytes(), "estate.sqlite-wal", in: s)

        expectEncryptedRefusal(s, estate: "estate.sqlite")
        assertNothingWritten(s)
        #expect(try Data(contentsOf: s.keyDir.appendingPathComponent("estate.sqlite-wal")) == ciphertextBytes())
    }
}

#endif
