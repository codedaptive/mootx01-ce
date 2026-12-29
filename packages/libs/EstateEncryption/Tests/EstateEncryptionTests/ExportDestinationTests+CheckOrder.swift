// ExportDestinationTests+CheckOrder.swift
//
// The export's source and key checks run before its destination check: a wrong-length key is
// reported even when the destination is the source, and a non-plaintext source even when the
// destination exists. Default lane.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// Key lengths the export refuses. A refusal for one of these must come from the
/// key check, which runs before the destination check.
private let destinationWrongKeyLengths = [31, 33, 0]

/// The non-plaintext source kinds for V15. Each is refused by the source check,
/// which runs before the destination check.
enum NonPlaintextDestinationSource: String, CaseIterable, Sendable {
    case ciphertext
    case empty
    case absent
}

extension ExportDestinationTests {

    /// A key that is not 32 bytes is refused with the keying error even when the
    /// destination is the source. The key check runs before the destination check,
    /// so the same-file refusal does not appear. The source is untouched.
    @Test(arguments: destinationWrongKeyLengths)
    func aWrongLengthKeyWithTheSourceAsDestinationReportsTheKeyingError(length: Int) throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let bytesBefore = bytes(at: source)
        let entriesBefore = try directoryEntries(dir)

        let thrown = thrownByExport(
            from: source, to: source, key: Data(repeating: 0xAB, count: length))
        #expect(
            thrown as? Migrator.MigrationError == keyingRefusal(),
            "key of \(length) bytes: thrown \(describeThrown(thrown, ifNone: noExportError))")
        #expect(
            bytes(at: source) == bytesBefore,
            "key of \(length) bytes: the refused export changed the source")
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "key of \(length) bytes: the directory changed from \(entriesBefore) to \(entriesAfter)")
    }

    /// A source that is not plaintext is refused with `sourceNotPlaintext` even when
    /// the destination already exists. The existing file is untouched, so the
    /// source check runs before the existence check.
    @Test(arguments: NonPlaintextDestinationSource.allCases)
    func aNonPlaintextSourceIsRefusedBeforeAnExistingDestinationIsChecked(
        kind: NonPlaintextDestinationSource
    ) throws {
        let dir = try destinationScratchDirectory()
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
        let existing = dir.appendingPathComponent("existing.txt")
        try Data("keep me\n".utf8).write(to: existing)
        let bytesBefore = bytes(at: existing)

        let thrown = thrownByExport(from: source, to: existing, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == .sourceNotPlaintext(path: source.path),
            "\(kind.rawValue) source: thrown \(describeThrown(thrown, ifNone: noExportError))")
        #expect(
            bytes(at: existing) == bytesBefore,
            "\(kind.rawValue) source: the refused export changed the existing file")
    }
}
