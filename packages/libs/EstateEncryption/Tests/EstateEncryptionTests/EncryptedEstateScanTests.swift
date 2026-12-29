// EncryptedEstateScanTests.swift
//
// encryptedEstate(in:), the R-78 directory scan. The leading [./] in the filter
// excludes the default lane's PublicEncryptedEstateScanTests.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]EncryptedEstateScanTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).
// emptyPathScansAsCurrentDirectory lists the process's working directory without
// writing there or changing it; this file does not set that working directory.
// It may read estate.json and *.sqlite headers, following *.sqlite links to their
// targets, and lstat -wal/-journal siblings. Foundation stats . and /k while
// building URLs.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

@Suite("encryptedEstate: the R-78 directory scan")
struct EncryptedEstateScanTests {

    /// A directory that does not exist holds nothing. That is nil, not an error.
    @Test("a missing directory holds no estate")
    func missingDirectoryIsNil() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let absent = s.root.appendingPathComponent("absent", isDirectory: true)
        #expect(try Migrator.encryptedEstate(in: absent) == nil)
    }

    /// The candidates are names ending `.sqlite`, matched byte for byte. The
    /// lowest name by bytes is returned, so `a.sqlite` comes before `b.sqlite`,
    /// and `Z.sqlite` before `a.sqlite`: uppercase bytes sort first, so the scan
    /// does not fold case. The pair differs by more than case, because on the
    /// case-insensitive APFS default `B.sqlite` and `b.sqlite` are one entry.
    @Test("a ciphertext .sqlite candidate is named; the lowest name by bytes is returned", arguments: [
        (["b.sqlite", "a.sqlite"], "a.sqlite"),
        (["a.sqlite", "Z.sqlite"], "Z.sqlite"),
    ] as [([String], String)])
    func lowestCiphertextCandidateIsNamed(_ names: [String], _ expected: String) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        for name in names { try plant(ciphertextBytes(), name, in: s) }
        #expect(try Migrator.encryptedEstate(in: s.keyDir) == expected)
    }

    /// Each `.sqlite` store the libraries write is a candidate, and a ciphertext
    /// one is the entry the scan names: GeniusLocusKit's `estate.sqlite` and
    /// `estate.queue.sqlite`, moot-mgr's flat `<uuid>.sqlite`, and CorpusKit's
    /// import shard.
    @Test("a ciphertext .sqlite store of each kind is the candidate the scan names", arguments: [
        "estate.sqlite",
        "estate.queue.sqlite",
        "6f1c2a90-3b7e-4d1a-9c55-0e2f8b7a4d10.sqlite",
        "import-shard-default-s0.sqlite",
    ])
    func ciphertextSqliteStoreOfEachKindIsNamed(_ name: String) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(ciphertextBytes(), name, in: s)
        #expect(try Migrator.encryptedEstate(in: s.keyDir) == name)
    }

    /// A name that is not a `.sqlite` database name is not a candidate: the case
    /// differs, a sidecar, a longer extension, a `.bak`, or a staging or
    /// sidelined copy follows the suffix, or the name ends `.sqlite3` or `.db`.
    /// Ciphertext bytes under each still do not block.
    @Test("a ciphertext name that does not end in .sqlite does not block", arguments: [
        "X.SQLITE", "x.sqlite-wal", "x.sqlite-journal", "x.sqlite-shm", "x.sqlitex",
        "x.sqlite.bak", "x.sqlite.encrypting", "x.sqlite.pre-encryption",
        "x.sqlite3", "x.db", "x.db-wal",
    ])
    func nonSuffixCiphertextDoesNotBlock(_ name: String) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(ciphertextBytes(), name, in: s)
        #expect(try Migrator.encryptedEstate(in: s.keyDir) == nil)
    }

    /// A `.sqlite` candidate that does not classify ciphertext does not block:
    /// plaintext (the SQLite magic) or zero-length (`.empty`).
    @Test("a plaintext or zero-length .sqlite does not block", arguments: [
        ("x.sqlite", plaintextBytes()),
        ("x.sqlite", Data()),
    ] as [(String, Data)])
    func plaintextOrEmptyCandidateDoesNotBlock(_ name: String, _ bytes: Data) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(bytes, name, in: s)
        #expect(try Migrator.encryptedEstate(in: s.keyDir) == nil)
    }

    /// A directory named like a database reads `.absent`, so it does not block.
    @Test("a directory named x.sqlite does not block")
    func directoryNamedDatabaseDoesNotBlock() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try FileManager.default.createDirectory(
            at: s.keyDir.appendingPathComponent("x.sqlite", isDirectory: true),
            withIntermediateDirectories: false)
        #expect(try Migrator.encryptedEstate(in: s.keyDir) == nil)
    }

    /// The scan reads only the key directory's own entries, so a ciphertext
    /// candidate inside a `shards/` subdirectory does not block.
    @Test("ciphertext candidates inside a subdirectory do not block")
    func subdirectoryCandidatesDoNotBlock() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let shards = s.keyDir.appendingPathComponent("shards", isDirectory: true)
        try FileManager.default.createDirectory(at: shards, withIntermediateDirectories: false)
        try ciphertextBytes().write(to: shards.appendingPathComponent("x.sqlite"))
        #expect(try Migrator.encryptedEstate(in: s.keyDir) == nil)
    }

    /// Only the top-level `"encryption"` member with the exact string value
    /// `"encrypted"` records an encrypted estate. Each manifest here is read
    /// and does not block.
    @Test("a manifest that does not record encrypted does not block", arguments: [
        Data(#"{"encryption":"plaintext"}"#.utf8),
        Data(#"{"encryption":"Encrypted"}"#.utf8),
        Data(#"{"encryption":true}"#.utf8),
        Data(#"{"encryption":["encrypted"]}"#.utf8),
        Data(#"{"name":"encrypted"}"#.utf8),
        Data(#"{"inner":{"encryption":"encrypted"}}"#.utf8),
        Data(#"["encrypted"]"#.utf8),
        Data(#""encrypted""#.utf8),
        Data("encryption: encrypted\n".utf8),
        Data(),
        Data(#"{"encryption":"encrypted""#.utf8) + Data([0xFF, 0x7D]),
        // JSON5 forms, which neither port's `json_valid` accepts.
        Data(#"{encryption:"encrypted"}"#.utf8),
        Data(#"{"encryption":"encrypted",}"#.utf8),
        Data(#"{"encryption":"encrypted"/* c */}"#.utf8),
        // Duplicate members: the first one decides, in both ports.
        Data(#"{"encryption":"plaintext","encryption":"encrypted"}"#.utf8),
    ] as [Data])
    func manifestNotRecordingEncrypted(_ bytes: Data) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(bytes, "estate.json", in: s)
        #expect(try Migrator.encryptedEstate(in: s.keyDir) == nil)
    }

    /// Formatting does not matter: a pretty-printed manifest, a reordered one,
    /// and one with only the `encryption` member all record an encrypted estate.
    @Test("a manifest recording encrypted blocks whatever its formatting", arguments: [
        manifest("encrypted"),
        Data("{\n  \"name\" : \"default\",\n  \"encryption\" : \"encrypted\"\n}\n".utf8),
        Data(#"{"encryption":"encrypted"}"#.utf8),
        // Duplicate members: the first one decides, in both ports.
        Data(#"{"encryption":"encrypted","encryption":"plaintext"}"#.utf8),
        // SQLite reads the text up to the first NUL, in both ports.
        Data(#"{"encryption":"encrypted"}"#.utf8) + Data([0x00, 0x78]),
    ] as [Data])
    func manifestRecordingEncrypted(_ bytes: Data) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(bytes, "estate.json", in: s)
        #expect(try Migrator.encryptedEstate(in: s.keyDir) == "estate.json")
    }

    /// A manifest of exactly 65536 bytes is within the limit and is read.
    @Test("a manifest at the 65536-byte limit is read")
    func manifestAtTheLimitIsRead() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        var bytes = Data(#"{"encryption":"encrypted"}"#.utf8)
        bytes.append(Data(repeating: 0x20, count: 65_536 - bytes.count))
        try plant(bytes, "estate.json", in: s)
        #expect(try Migrator.encryptedEstate(in: s.keyDir) == "estate.json")
    }

    /// One leading UTF-8 byte-order mark is not part of the JSON: an encrypted
    /// manifest written with a BOM still blocks and a plaintext one does not.
    @Test("a manifest with a leading byte-order mark is read without it", arguments: [
        ("encrypted", "estate.json" as String?),
        ("plaintext", nil),
    ])
    func manifestWithByteOrderMark(_ encryption: String, _ expected: String?) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(Data([0xEF, 0xBB, 0xBF]) + manifest(encryption), "estate.json", in: s)
        #expect(try Migrator.encryptedEstate(in: s.keyDir) == expected)
    }

    /// What the shape check passes: escapes inside member values, brackets and
    /// colons inside strings, and nesting of exactly 1000 levels are read as
    /// JSON. The object is level 1, so 999 arrays inside it reach 1000.
    @Test("a manifest with escaped values or nesting at the limit is read", arguments: [
        (#"{"encryption":"encrypted","note":"a\"b\\c:"}"#, "estate.json" as String?),
        (#"{"note":"x\":","encryption":"encrypted"}"#, "estate.json"),
        // The second backslash is the escaped one, so u0000 after it is plain text.
        (#"{"encryption":"encrypted","x":"\\u0000"}"#, "estate.json"),
        (#"{"encryption":"encrypted","note":""# + String(repeating: "[", count: 1100) + #""}"#,
         "estate.json"),
        (#"{"encryption":"encrypted","x":"# + nestedArrays(999) + "}", "estate.json"),
        (nestedArrays(1000), nil),
    ] as [(String, String?)])
    func manifestShapeAccepted(_ text: String, _ expected: String?) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try plant(Data(text.utf8), "estate.json", in: s)
        #expect(try Migrator.encryptedEstate(in: s.keyDir) == expected)
    }

    /// AMBER 3: an empty path is listed as the current directory, exactly as
    /// `.` is. `URL(string: "file:")` is a file URL with an empty path;
    /// `URL(string: "")` is nil and `URL(fileURLWithPath: "")` resolves to the
    /// working directory. The working directory is never changed.
    ///
    /// This is the one test here that reads outside a scratch directory: the
    /// two `encryptedEstate` calls list the working directory read-only and
    /// write nothing. The equality holds whatever that directory holds, and
    /// no Keychain is touched (R-317).
    @Test("an empty directory path scans as the current directory")
    func emptyPathScansAsCurrentDirectory() throws {
        let empty = try #require(URL(string: "file:"))
        try #require(empty.path.isEmpty, "premise: this URL form has an empty path")
        #expect(Migrator.scanDirectory(empty).path == URL(fileURLWithPath: ".").path)
        #expect(Migrator.scanDirectory(URL(fileURLWithPath: "/k")).path == "/k")
        #expect(try Migrator.encryptedEstate(in: empty)
            == Migrator.encryptedEstate(in: URL(fileURLWithPath: ".")))
    }
}

#endif
