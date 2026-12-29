// ExportDestinationTests+SourceSpellings.swift
//
// The same-file refusal for a destination that names the source or one of its siblings by
// another spelling: a sibling name, a case variant of an absent sibling on a case-insensitive
// volume, and a dot-segment path. Default lane.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// A WAL-mode plaintext estate at `dir/source.sqlite`, checkpointed and closed.
/// Closing the last connection removes its `-wal` and `-shm`, so the source is
/// left with no siblings. The header stays plaintext.
private func walSourceWithoutSiblings(in dir: URL) throws -> URL {
    let source = dir.appendingPathComponent("source.sqlite")
    do {
        let db = try Migrator.openRaw(path: source.path)
        defer { sqlite3_close_v2(db) }
        try Migrator.exec(
            db,
            sql: """
                PRAGMA journal_mode = WAL;
                CREATE TABLE t (v INTEGER);
                INSERT INTO t VALUES (1), (2), (3);
                PRAGMA wal_checkpoint(TRUNCATE);
                """,
            step: "seed")
    }
    return source
}

/// True when the temp volume is case-insensitive: a file made as `probe` is found
/// as `PROBE`. Read once, when the case-variant test is discovered, to decide its
/// `.enabled(if:)` trait. A probe that cannot write returns true, so the test runs
/// and reports the real write error instead of being skipped without a reason.
private func tempVolumeIsCaseInsensitive() -> Bool {
    guard let dir = try? destinationScratchDirectory() else { return true }
    defer { try? FileManager.default.removeItem(at: dir) }
    let probe = dir.appendingPathComponent("probe")
    guard (try? Data("x".utf8).write(to: probe)) != nil else { return true }
    defer { try? FileManager.default.removeItem(at: probe) }
    return entryExists(dir.appendingPathComponent("PROBE").path)
}

extension ExportDestinationTests {

    /// A destination that names a sibling of the source is refused with the
    /// same-file refusal, for each of `-wal`, `-shm` and `-journal`. The source is a
    /// WAL-mode database, checkpointed and closed, so none of its siblings exists:
    /// the refusal rests on the name, not on a file being there. The source keeps
    /// its bytes, and nothing is created beside it.
    @Test(arguments: ["-wal", "-shm", "-journal"])
    func aDestinationNamingASiblingOfTheSourceIsRefusedAndNoSiblingIsCreated(
        suffix: String
    ) throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try walSourceWithoutSiblings(in: dir)
        #expect(
            Migrator.detectEstateFileState(at: source) == .plaintext,
            "test premise: the WAL-mode source still classifies as plaintext")
        #expect(
            !entryExists(source.path + "-wal") && !entryExists(source.path + "-shm"),
            "test premise: the checkpointed source has no -wal or -shm")
        let sourceBytes = bytes(at: source)
        let entriesBefore = try directoryEntries(dir)
        let sibling = URL(fileURLWithPath: source.path + suffix)

        let thrown = thrownByExport(from: source, to: sibling, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == sourceIsDestinationRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(bytes(at: source) == sourceBytes, "the refused export changed the source bytes")
        #expect(
            Migrator.detectEstateFileState(at: source) == .plaintext,
            "the source no longer classifies as plaintext")
        #expect(!entryExists(sibling.path), "the refused export created \(sibling.lastPathComponent)")
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the refused export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }

    /// A destination that spells an ABSENT source sibling in another case names that
    /// sibling on a case-insensitive volume, but no path comparison sees it:
    /// `source.sqlite-WAL` is not `source.sqlite-wal` as a string, and it does not
    /// exist yet, so the device and inode check of step 4 finds nothing to compare.
    /// SQLite opens the source's WAL as `source.sqlite-wal`, which on such a volume
    /// is the file the export would create. The check after the exclusive create
    /// (step 7) compares the new file's device and inode with the source and each
    /// of its siblings, so the call is refused as the source database and the file
    /// it just made is removed. Each spelling changes the case of a different part
    /// of the name: the suffix, the base name, or both.
    ///
    /// The test is enabled only on a case-insensitive temp volume, decided by
    /// `tempVolumeIsCaseInsensitive()` when the test is discovered. On a
    /// case-sensitive volume (a Linux temp dir) these spellings name different
    /// files and there is nothing to refuse, so the test is skipped with that
    /// stated reason.
    @Test(
        .enabled(
            if: tempVolumeIsCaseInsensitive(),
            "the temp volume is case-sensitive: these spellings name different files, so there is nothing to refuse"),
        arguments: [
            "source.sqlite-WAL", "source.sqlite-SHM", "source.sqlite-JOURNAL",
            "SOURCE.sqlite-wal", "SOURCE.SQLITE-shm", "Source.sqlite-Journal",
        ])
    func aCaseVariantOfAnAbsentSourceSiblingIsRefusedAndNothingIsLeft(
        spelling: String
    ) throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try walSourceWithoutSiblings(in: dir)
        #expect(
            !entryExists(source.path + "-wal") && !entryExists(source.path + "-shm"),
            "test premise: the checkpointed source has no -wal or -shm")
        let sourceBytes = bytes(at: source)
        let entriesBefore = try directoryEntries(dir)
        let destination = dir.appendingPathComponent(spelling)

        let thrown = thrownByExport(from: source, to: destination, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == sourceIsDestinationRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(bytes(at: source) == sourceBytes, "the refused export changed the source bytes")
        #expect(
            Migrator.detectEstateFileState(at: source) == .plaintext,
            "the source no longer classifies as plaintext")
        #expect(!entryExists(destination.path), "the refused export left \(spelling)")
        for suffix in ["-wal", "-shm", "-journal"] {
            #expect(
                !entryExists(source.path + suffix),
                "the refused export left a file at the source's \(suffix)")
        }
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the refused export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }

    /// A dot-segment spelling of the source path names the source, and the export
    /// refuses it with the same-file refusal. The source keeps its bytes.
    @Test func aDotSegmentSpellingOfTheSourceIsRefusedAndTheSourceIsKept() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let spelled = URL(fileURLWithPath: dir.path + "/./source.sqlite")
        #expect(spelled.path != source.path, "test premise: the spelling differs from the source path")
        let sourceBytes = bytes(at: source)
        let entriesBefore = try directoryEntries(dir)

        let thrown = thrownByExport(from: source, to: spelled, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == sourceIsDestinationRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(bytes(at: source) == sourceBytes, "the refused export changed the source bytes")
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the refused export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }

    /// A dot-segment spelling of a sibling of the source, `dir/sub/../source.sqlite-wal`,
    /// names the sibling. The export refuses it with the same-file refusal and
    /// creates nothing. The sibling does not exist, so only the resolved name shows
    /// it is the source's `-wal`.
    @Test func aDotSegmentSpellingOfASiblingOfTheSourceIsRefusedAndNoSiblingIsCreated() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        try FileManager.default.createDirectory(
            at: dir.appendingPathComponent("sub", isDirectory: true),
            withIntermediateDirectories: false)
        let spelled = URL(fileURLWithPath: dir.path + "/sub/../source.sqlite-wal")
        #expect(
            spelled.path != source.path + "-wal",
            "test premise: the spelling differs from the sibling's path")
        #expect(!entryExists(source.path + "-wal"), "test premise: the source has no -wal")
        let sourceBytes = bytes(at: source)
        let entriesBefore = try directoryEntries(dir)

        let thrown = thrownByExport(from: source, to: spelled, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == sourceIsDestinationRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(bytes(at: source) == sourceBytes, "the refused export changed the source bytes")
        #expect(!entryExists(source.path + "-wal"), "the refused export created the source's -wal")
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the refused export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }
}
