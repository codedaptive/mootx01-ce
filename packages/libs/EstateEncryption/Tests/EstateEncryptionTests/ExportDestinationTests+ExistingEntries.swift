// ExportDestinationTests+ExistingEntries.swift
//
// The export's existence refusal: an existing plaintext database, ciphertext estate, text file,
// directory or dangling symbolic link at the destination is refused and kept. Default lane.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

extension ExportDestinationTests {

    /// An existing plaintext database at the destination is refused with the
    /// existence refusal, and its bytes are unchanged. The export does not open or
    /// copy into a file that is already there.
    @Test func anExistingPlaintextDatabaseIsRefusedAndKept() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let existing = dir.appendingPathComponent("existing.sqlite")
        try seedPlaintext(at: existing, sql: "CREATE TABLE u (w INTEGER); INSERT INTO u VALUES (9);")
        let bytesBefore = bytes(at: existing)
        let entriesBefore = try directoryEntries(dir)
        #expect(bytesBefore != nil, "test premise: the existing database is readable before the call")

        let thrown = thrownByExport(from: source, to: existing, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == destinationExistsRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(bytes(at: existing) == bytesBefore, "the refused export changed the existing database")
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the refused export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }

    /// An existing encrypted estate at the destination, made by an earlier
    /// successful export, is refused with the existence refusal and kept. The
    /// second call uses the same key, so only the existence check can refuse it.
    @Test func anExistingCiphertextEstateIsRefusedAndKept() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let destination = dir.appendingPathComponent("encrypted.sqlite")
        try Migrator.exportEncryptedCopy(from: source, to: destination, key: destinationTestKey)
        #expect(
            Migrator.detectEstateFileState(at: destination) == .ciphertext,
            "test premise: the first export produced a ciphertext estate")
        let bytesBefore = bytes(at: destination)
        let entriesBefore = try directoryEntries(dir)

        let thrown = thrownByExport(from: source, to: destination, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == destinationExistsRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(
            bytes(at: destination) == bytesBefore,
            "the refused export changed the existing ciphertext estate")
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the refused export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }

    /// An existing text file at the destination is refused with the existence
    /// refusal, and its bytes are unchanged.
    @Test func anExistingTextFileIsRefusedAndKept() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let notes = dir.appendingPathComponent("notes.txt")
        try Data("this is not a database\n".utf8).write(to: notes)
        let bytesBefore = bytes(at: notes)

        let thrown = thrownByExport(from: source, to: notes, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == destinationExistsRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(bytes(at: notes) == bytesBefore, "the refused export changed the text file")
    }

    /// An existing directory at the destination is refused with the existence
    /// refusal. The directory and the file inside it are still there afterwards.
    /// A failed export that treated the directory as its own would remove it.
    @Test func anExistingDirectoryIsRefusedAndKept() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let folder = dir.appendingPathComponent("folder.sqlite", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: false)
        let sentinel = folder.appendingPathComponent("keep.txt")
        try Data("keep".utf8).write(to: sentinel)

        let thrown = thrownByExport(from: source, to: folder, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == destinationExistsRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        // The listing is read without throwing. A failed export that removes the
        // directory leaves no listing to read, and that must fail the expectations
        // below, not end the test with an error.
        #expect(entryExists(folder.path), "the refused export removed the directory")
        let folderEntries = (try? directoryEntries(folder)) ?? []
        #expect(
            folderEntries == ["keep.txt"],
            "the refused export changed the directory's contents: \(folderEntries)")
        #expect(bytes(at: sentinel) == Data("keep".utf8), "the refused export changed the file inside")
    }

    /// A dangling symbolic link at the destination is refused with the existence
    /// refusal, because the check reads the link itself. ATTACH would follow the
    /// link and create its target, so the target must still be absent, and the
    /// link must still be there.
    @Test func aDanglingSymbolicLinkIsRefusedAndNotFollowed() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let missing = dir.appendingPathComponent("missing.sqlite")
        let link = dir.appendingPathComponent("dangling.sqlite")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: missing)
        #expect(!entryExists(missing.path), "test premise: the link's target starts absent")
        let entriesBefore = try directoryEntries(dir)

        let thrown = thrownByExport(from: source, to: link, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == destinationExistsRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(
            !entryExists(missing.path),
            "the export created the link's target \(missing.path)")
        #expect(
            symbolicLinkTarget(at: link) == missing.path,
            "the dangling symbolic link is gone or changed")
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the refused export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }
}
