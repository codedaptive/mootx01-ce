// EstateFileStateTests+EmptyFile.swift
//
// detectEstateFileState's `.empty` rules: a zero-length regular file is `.empty` only with one
// link and no live, linked or hard-linked `-wal` or `-journal` sibling, and an empty file is not
// a conversion source. Default lane. The suite is in EstateFileStateTests.swift.

import Foundation
import Testing
@testable import EstateEncryption

private typealias Migrator = EstateEncryptionMigrator

extension EstateFileStateTests {
    /// C-3 / R-55: a zero-length file whose `-wal` or `-journal` holds bytes is
    /// not a new database: SQLite would read (and may discard) that sibling on
    /// open.
    /// Only absent or zero-length regular siblings leave it `.empty`; a
    /// sibling that is a link is `.ciphertext` even when it points at an
    /// empty file, because the sibling is classified with `lstat`, never
    /// followed.
    @Test func anEmptyFileWithALiveSiblingIsCiphertext() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let empty = dir.appendingPathComponent("estate.sqlite")
        try Data().write(to: empty)
        let wal = dir.appendingPathComponent("estate.sqlite-wal")
        let journal = dir.appendingPathComponent("estate.sqlite-journal")
        let fm = FileManager.default

        try Data().write(to: wal)
        try Data().write(to: journal)
        #expect(Migrator.detectEstateFileState(at: empty) == .empty, "zero-length siblings")

        try Data([1]).write(to: wal)
        #expect(Migrator.detectEstateFileState(at: empty) == .ciphertext, "-wal with bytes")
        try fm.removeItem(at: wal)

        try Data([1]).write(to: journal)
        #expect(Migrator.detectEstateFileState(at: empty) == .ciphertext, "-journal with bytes")
        try fm.removeItem(at: journal)

        try fm.createDirectory(at: wal, withIntermediateDirectories: false)
        #expect(Migrator.detectEstateFileState(at: empty) == .ciphertext, "-wal directory")
        try fm.removeItem(at: wal)

        let target = dir.appendingPathComponent("elsewhere-empty")
        try Data().write(to: target)
        try fm.createSymbolicLink(at: wal, withDestinationURL: target)
        #expect(Migrator.detectEstateFileState(at: empty) == .ciphertext, "-wal link to an empty file")
        try fm.removeItem(at: wal)

        #expect(Migrator.detectEstateFileState(at: empty) == .empty, "no siblings")
    }

    /// R-55: `.empty` needs `st_nlink == 1` on `lstat` and on `fstat`, so no
    /// key is written into an inode reachable by another name. A zero-length
    /// regular file with a second hard link is `.ciphertext` at both names.
    /// Once the second name is unlinked, the file is `.empty` again, so the
    /// link count, and nothing else, decided the first result.
    @Test func anEmptyFileWithASecondHardLinkIsCiphertext() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        try Data().write(to: estate)
        let alias = dir.appendingPathComponent("alias.sqlite")
        try #require(link(estate.path, alias.path) == 0, "link(2) must succeed")
        #expect(Migrator.detectEstateFileState(at: estate) == .ciphertext, "estate.sqlite with a second name")
        #expect(Migrator.detectEstateFileState(at: alias) == .ciphertext, "alias.sqlite, the second name")
        try FileManager.default.removeItem(at: alias)
        #expect(Migrator.detectEstateFileState(at: estate) == .empty, "estate.sqlite with its link count back at one")
    }

    /// R-55, the `opened` record: `isEmptyRegularFile` must refuse a link added
    /// after `lstat`. The `lstat` record is taken before `link(2)` and shows one
    /// link; the `fstat` record is taken after it and shows two on the same
    /// inode, so only the `opened` link-count condition can refuse that pair.
    /// The pre-link pair is the positive control, so the test cannot pass by
    /// always returning false.
    @Test func emptyFileTestRefusesALinkAddedAfterLstat() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        try Data().write(to: estate)

        var atPath = stat()
        let lstatResult = lstat(estate.path, &atPath)
        try #require(lstatResult == 0, "lstat must succeed")
        let preLinkOpened = try openedStat(estate)
        #expect(
            Migrator.isEmptyRegularFile(atPath: atPath, opened: preLinkOpened),
            "positive control: one link at lstat and at fstat"
        )

        let alias = dir.appendingPathComponent("alias.sqlite")
        try #require(link(estate.path, alias.path) == 0, "link(2) must succeed")
        let postLinkOpened = try openedStat(estate)
        #expect(
            !Migrator.isEmptyRegularFile(atPath: atPath, opened: postLinkOpened),
            "a link added after lstat: the fstat record shows two links on the same inode"
        )
    }

    /// `fstat` of `url`, opened with `Migrator.estateHeaderOpenFlags`, the same
    /// flags the production header open uses.
    private func openedStat(_ url: URL) throws -> stat {
        let fd = open(url.path, Migrator.estateHeaderOpenFlags)
        try #require(fd >= 0, "open must succeed")
        defer { _ = close(fd) }
        var info = stat()
        let fstatResult = fstat(fd, &info)
        try #require(fstatResult == 0, "fstat must succeed")
        return info
    }

    @Test func anEmptyFileIsNotAConversionSource() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let empty = dir.appendingPathComponent("empty.sqlite")
        try Data().write(to: empty)
        let copy = dir.appendingPathComponent("copy.sqlite")
        #expect(throws: Migrator.MigrationError.sourceNotPlaintext(path: empty.path)) {
            try Migrator.exportEncryptedCopy(from: empty, to: copy, key: Data(repeating: 7, count: 32))
        }
    }

    /// A zero-length estate whose `-wal` is a zero-length file with a second
    /// hard link is `.ciphertext`. Another name for the sibling's inode can
    /// write bytes into it, so the sibling is not known to be empty. With the
    /// second name gone, the sibling has one link and the estate is `.empty`.
    @Test func anEmptyEstateWithAHardLinkedWalIsCiphertext() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        try Data().write(to: estate)
        let wal = dir.appendingPathComponent("estate.sqlite-wal")
        try Data().write(to: wal)
        let alias = dir.appendingPathComponent("wal-alias")
        try #require(link(wal.path, alias.path) == 0, "link(2) must succeed")
        #expect(Migrator.detectEstateFileState(at: estate) == .ciphertext, "-wal with a second name")
        try FileManager.default.removeItem(at: alias)
        #expect(Migrator.detectEstateFileState(at: estate) == .empty, "-wal back at one link")
    }

    /// The `-journal` form of the test above: a zero-length journal with a
    /// second hard link makes the estate `.ciphertext`.
    @Test func anEmptyEstateWithAHardLinkedJournalIsCiphertext() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        try Data().write(to: estate)
        let journal = dir.appendingPathComponent("estate.sqlite-journal")
        try Data().write(to: journal)
        let alias = dir.appendingPathComponent("journal-alias")
        try #require(link(journal.path, alias.path) == 0, "link(2) must succeed")
        #expect(Migrator.detectEstateFileState(at: estate) == .ciphertext, "-journal with a second name")
        try FileManager.default.removeItem(at: alias)
        #expect(Migrator.detectEstateFileState(at: estate) == .empty, "-journal back at one link")
    }

    /// The accepting case for a sibling: a zero-length `-journal` with one
    /// link leaves a zero-length estate `.empty`.
    @Test func anEmptyEstateWithASingleLinkJournalIsEmpty() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        try Data().write(to: estate)
        try Data().write(to: dir.appendingPathComponent("estate.sqlite-journal"))
        #expect(Migrator.detectEstateFileState(at: estate) == .empty)
    }
}
