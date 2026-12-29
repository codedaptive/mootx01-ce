// ExportDestinationTests.swift
//
// `exportEncryptedCopy(from:to:key:)` writes its ciphertext to a destination the
// caller names. These tests pin the destination guard (SPEC § 5.1). The guard
// runs after the source and key checks and before anything is opened or created:
//
//   - "the destination is the source database": the destination names the source
//     or one of its siblings (`source-wal`, `source-shm`, `source-journal`), under
//     any spelling. The check compares resolved paths, and for the source itself
//     also device and inode after following links, so a symbolic link or a hard
//     link to the source is caught. The sibling names are compared even when they
//     do not exist, so a destination naming the source's `-wal` is refused before
//     SQLite could open it. A destination that resolves to nothing is not the
//     source. One refusal comes after the create: on a case-insensitive volume a
//     case variant of an ABSENT source sibling (`S-WAL` for `s-wal`) passes the
//     spelling comparison, so the device and inode of the new file are compared
//     with the source family right after the create, and a match removes the file
//     just created and refuses. That test is enabled only on a case-insensitive
//     temp volume; on a case-sensitive one it is skipped with that stated reason.
//   - "the destination already exists": something sits in the destination family
//     (the destination, `-wal`, `-shm` and `-journal`), read without following
//     links. That covers a plaintext or encrypted database, a text file, a
//     directory, a dangling symbolic link, and a stale sibling beside an absent
//     destination. A dangling link is refused rather than followed, because ATTACH
//     would create its target. A stale sibling is refused rather than carried into
//     the export: opening a zero-length file, SQLite deletes a `-wal` or
//     `-journal` beside it.
//   - "the destination could not be checked": the path cannot be read, and the
//     error is not "no such file". A path under a regular file is one example.
//     Only `ENOENT` counts as absent.
//   - "the destination could not be created": the exclusive create failed for a
//     reason other than the file already existing, such as a read-only directory.
//
// Every refusal throws `sqlite(step: "attach", detail: ...)` with a fixed detail,
// so none carries the path or any key byte.
//
// The source check and the key check run first. So a non-plaintext source is
// reported whatever the destination holds, and a key that is not 32 bytes is
// reported even when the destination is the source. A refused call creates
// nothing and removes nothing.
//
// A failed export removes the destination it created, and each of `-wal`, `-shm`
// and `-journal` that was absent when it created the destination. A sibling that
// existed before the call is never removed. The destination is created
// exclusively, so the export never writes into a file it did not create.
//
// The destination's path is the one `path(percentEncoded: false)` returns. A path
// holding a space and a literal `%41` must land at that decoded path, the same
// path the guard checks.
//
// Default lane: unfenced.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// The export's destination guard: the same-file and existence refusals, the order
/// of the checks, and cleanup of a destination the export created.
@Suite("Export destination guard")
struct ExportDestinationTests {

    /// The destination is the source file itself. The export refuses with the
    /// same-file refusal, not the existence refusal, because the same-file check
    /// runs first. The source is byte-identical, still plaintext, and no entry is
    /// added or removed in the directory. Nothing is created beside the source.
    @Test func aDestinationThatIsTheSourceIsRefusedAndTheSourceIsKept() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let bytesBefore = bytes(at: source)
        let entriesBefore = try directoryEntries(dir)
        #expect(bytesBefore != nil, "test premise: the source is readable before the call")

        let thrown = thrownByExport(from: source, to: source, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == sourceIsDestinationRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(bytes(at: source) == bytesBefore, "the refused export changed the source bytes")
        #expect(
            Migrator.detectEstateFileState(at: source) == .plaintext,
            "the source no longer classifies as plaintext")
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the refused export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }

    /// A symbolic link to the source is the source by identity. The export refuses
    /// it with the same-file refusal. The source is byte-identical, and the link
    /// still points at the source.
    @Test func aSymbolicLinkToTheSourceIsRefusedAndTheLinkAndSourceAreKept() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let link = dir.appendingPathComponent("link.sqlite")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: source)
        let bytesBefore = bytes(at: source)
        let entriesBefore = try directoryEntries(dir)
        #expect(
            symbolicLinkTarget(at: link) == source.path,
            "test premise: the link points at the source before the call")

        let thrown = thrownByExport(from: source, to: link, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == sourceIsDestinationRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(bytes(at: source) == bytesBefore, "the refused export changed the source bytes")
        #expect(
            symbolicLinkTarget(at: link) == source.path,
            "the symbolic link is gone or no longer points at the source")
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the refused export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }

    /// A hard link to the source is another name for the same inode. The export
    /// refuses it with the same-file refusal. The source and the hard link both
    /// still hold the original bytes.
    @Test func aHardLinkToTheSourceIsRefusedAndTheSourceIsKept() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let link = dir.appendingPathComponent("hardlink.sqlite")
        try FileManager.default.linkItem(at: source, to: link)
        let bytesBefore = bytes(at: source)
        let entriesBefore = try directoryEntries(dir)
        #expect(bytes(at: link) == bytesBefore, "test premise: the hard link reads the source bytes")

        let thrown = thrownByExport(from: source, to: link, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == sourceIsDestinationRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(bytes(at: source) == bytesBefore, "the refused export changed the source bytes")
        #expect(bytes(at: link) == bytesBefore, "the refused export changed the hard link's bytes")
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the refused export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }
}
