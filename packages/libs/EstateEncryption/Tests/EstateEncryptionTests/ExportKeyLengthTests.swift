// ExportKeyLengthTests.swift
//
// `exportEncryptedCopy(from:to:key:)` takes the estate key as raw bytes, and the
// key must be exactly 32 of them. A key of any other length is refused before
// anything is opened or created: the call throws `sqlite(step: "keying", ...)`
// with the same fixed detail the `openRaw` refusal gives, the destination is not
// created, and neither are its `-wal`, `-shm` or `-journal` siblings. The error
// text never carries the key bytes.
//
// The checks run in this order: the source must be plaintext, then the key must
// be 32 bytes, then the destination path must be usable. So a short key with an
// empty destination reports the key, and a non-plaintext source reports the
// source whatever the key is.
//
// These tests pin the refusal for 31, 33 and 0 byte keys, the absence of key
// bytes from the error text, the acceptance of a 32 byte key, and the check order.
// Default lane: unfenced.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// A plaintext estate at `dir/source.sqlite` holding table `t` with one row. It is
/// built the way the other conversion tests build theirs: a raw open with no key,
/// one statement, then close. The connection is closed before the export runs.
private func plaintextEstate(in dir: URL) throws -> URL {
    let source = dir.appendingPathComponent("source.sqlite")
    let seed = try Migrator.openRaw(path: source.path)
    defer { sqlite3_close_v2(seed) }
    try Migrator.exec(
        seed, sql: "CREATE TABLE t (v INTEGER); INSERT INTO t VALUES (1);", step: "seed")
    return source
}

/// `count` bytes of 0xAB. Its hex is `abab` repeated, so a key that leaked into
/// an error text shows up as `abab`, and the tests search the text for that. The
/// export's errors are built without the key, so a hit means the key leaked.
private func distinctiveKey(count: Int) -> Data {
    Data(repeating: 0xAB, count: count)
}

/// Key lengths that the export must refuse: one below and one above the 32-byte
/// raw key, and the empty key.
private let wrongLengthKeys = [31, 33, 0]

/// Refusal of a key that is not 32 bytes, acceptance of a 32 byte key, and the
/// order in which the export checks its inputs.
@Suite("Export key length")
struct ExportKeyLengthTests {

    /// Source kinds that are not a plaintext database. Each is refused by the
    /// source check, which runs before the key check.
    enum NonPlaintextSource: String, CaseIterable, Sendable {
        case ciphertext
        case empty
        case absent
    }

    /// A key of 31, 33 or 0 bytes is refused with the keying error. The destination
    /// is an ordinary path, so only the key check can refuse the call.
    @Test(arguments: wrongLengthKeys)
    func aKeyOfTheWrongLengthIsRefusedWithTheKeyingError(length: Int) throws {
        let dir = try makeScratchDirectory(prefix: "ee-exportkey")
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextEstate(in: dir)
        let destination = dir.appendingPathComponent("encrypted.sqlite")
        #expect(
            !FileManager.default.fileExists(atPath: destination.path),
            "test premise: the destination starts absent")

        let thrown = thrownByExport(
            from: source, to: destination, key: distinctiveKey(count: length))
        #expect(
            thrown as? Migrator.MigrationError == keyingRefusal(),
            "key of \(length) bytes: thrown \(describeThrown(thrown, ifNone: noExportError))")
    }

    /// A refused export creates nothing: not the destination, not its `-wal`,
    /// `-shm` or `-journal` siblings, and no other entry in the directory.
    @Test(arguments: wrongLengthKeys)
    func aRefusedExportLeavesNoDestinationOrSiblingBehind(length: Int) throws {
        let dir = try makeScratchDirectory(prefix: "ee-exportkey")
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextEstate(in: dir)
        let destination = dir.appendingPathComponent("encrypted.sqlite")
        let before = try directoryEntries(dir)

        _ = thrownByExport(from: source, to: destination, key: distinctiveKey(count: length))

        for suffix in ["", "-wal", "-shm", "-journal"] {
            let path = destination.path + suffix
            #expect(
                !FileManager.default.fileExists(atPath: path),
                "key of \(length) bytes: a refused export left \(path)")
        }
        let after = try directoryEntries(dir)
        #expect(
            after == before,
            "key of \(length) bytes: the directory changed from \(before) to \(after)")
    }

    /// The error text names no key byte. The test first requires that something
    /// was thrown, so it cannot pass on a call that returned without an error.
    @Test(arguments: wrongLengthKeys)
    func theRefusalTextNamesNoKeyByte(length: Int) throws {
        let dir = try makeScratchDirectory(prefix: "ee-exportkey")
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextEstate(in: dir)
        let destination = dir.appendingPathComponent("encrypted.sqlite")

        let thrown = thrownByExport(
            from: source, to: destination, key: distinctiveKey(count: length))
        #expect(thrown != nil, "key of \(length) bytes: nothing was thrown, so there is no error text to check")
        guard let error = thrown else { return }

        let described = String(describing: error)
        let reflected = String(reflecting: error)
        #expect(
            !described.lowercased().contains("abab"),
            "key of \(length) bytes: the error description names key bytes: \(described)")
        #expect(
            !reflected.lowercased().contains("abab"),
            "key of \(length) bytes: the reflected error names key bytes: \(reflected)")
    }

    /// A 32 byte key still exports. The destination appears, and it reads back as
    /// a ciphertext estate.
    @Test func aThirtyTwoByteKeyStillExportsACiphertextCopy() throws {
        let dir = try makeScratchDirectory(prefix: "ee-exportkey")
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextEstate(in: dir)
        let destination = dir.appendingPathComponent("encrypted.sqlite")

        try Migrator.exportEncryptedCopy(
            from: source, to: destination, key: distinctiveKey(count: 32))

        #expect(FileManager.default.fileExists(atPath: destination.path))
        #expect(Migrator.detectEstateFileState(at: destination) == .ciphertext)
    }

    /// The source check runs first. A source that is not plaintext is refused with
    /// `sourceNotPlaintext` even when the key is also the wrong length, and nothing
    /// is created at the destination.
    @Test(arguments: NonPlaintextSource.allCases)
    func aSourceThatIsNotPlaintextIsRefusedBeforeTheKeyIsChecked(
        kind: NonPlaintextSource
    ) throws {
        let dir = try makeScratchDirectory(prefix: "ee-exportkey")
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = dir.appendingPathComponent("source.sqlite")
        switch kind {
        case .ciphertext:
            try Data(repeating: 0xAA, count: 64).write(to: source)
        case .empty:
            try Data().write(to: source)
        case .absent:
            break
        }
        let destination = dir.appendingPathComponent("encrypted.sqlite")

        let thrown = thrownByExport(
            from: source, to: destination, key: distinctiveKey(count: 31))
        #expect(
            thrown as? Migrator.MigrationError == Migrator.MigrationError.sourceNotPlaintext(path: source.path),
            "\(kind.rawValue) source: thrown \(describeThrown(thrown, ifNone: noExportError))")
        #expect(
            !FileManager.default.fileExists(atPath: destination.path),
            "\(kind.rawValue) source: a refused export created the destination")
    }

    /// The key check runs before the destination check. A plaintext source with a
    /// 31 byte key and an empty destination path reports the keying error, not the
    /// attach error that the empty path would give on its own.
    @Test func aShortKeyWithAnEmptyDestinationReportsTheKeyingError() throws {
        let dir = try makeScratchDirectory(prefix: "ee-exportkey")
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextEstate(in: dir)
        // A NUL in the file name leaves a URL whose path is empty on this
        // platform. The premise below confirms that before the test relies on it.
        let emptied = dir.appendingPathComponent("a\u{0}b.sqlite")
        #expect(emptied.path == "", "test premise: the NUL path reads as empty, got \(emptied.path)")
        let before = try directoryEntries(dir)

        let thrown = thrownByExport(from: source, to: emptied, key: distinctiveKey(count: 31))
        #expect(
            thrown as? Migrator.MigrationError == keyingRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        let after = try directoryEntries(dir)
        #expect(after == before, "the refused export changed the directory from \(before) to \(after)")
    }
}
