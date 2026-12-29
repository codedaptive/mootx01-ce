// EncryptingDirGuardTests+RemoveDatabase.swift
//
// The removal: `removeDatabase(at:)` removes only entries that lstat says are not directories,
// keeps a directory at the path or at a `-journal`, `-wal` or `-shm` sibling with its contents,
// and unlinks a symbolic link without following it (T5a, T5b, T6). Integration group; the
// suite and the behaviours it covers are described in EncryptingDirGuardTests.swift.

import EstateEncryption
import EstateEncryptionTestSupport
import Foundation
import Testing

private typealias Migrator = EstateEncryptionMigrator

extension EncryptingDirGuardTests {
    /// T5a. `removeDatabase` on a directory that holds a file. The directory is the path it is
    /// given, so it is left in place with its contents. Only a regular file is removed.
    @Test("T5a: removeDatabase leaves a directory at the path and its contents in place")
    func t05aRemoveDatabaseKeepsADirectoryAtThePath() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plantDirectory(at: dir.appendingPathComponent("held.sqlite", isDirectory: true))
        let path = dir.appendingPathComponent("held.sqlite").path

        Migrator.removeDatabase(at: URL(fileURLWithPath: path))

        #expect(directoryIsIntact(path), "removeDatabase changed the directory at the path or its inner file")
    }

    /// T5b. A regular file at `<path>` with a directory at `<path>` plus one sibling suffix. The
    /// regular file is removed, and the directory at the sibling name is left in place with its
    /// contents. `-journal` and `-wal` are the names the contract pins. `-shm` is the third name
    /// `removeDatabase` clears, so it gets the same check.
    @Test(
        "T5b: removeDatabase removes the regular file and keeps a directory at a sibling name",
        arguments: ["-journal", "-wal", "-shm"])
    func t05bRemoveDatabaseKeepsASiblingDirectory(suffix: String) throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("held.sqlite")
        try staleBytes.write(to: path)
        try plantDirectory(at: dir.appendingPathComponent("held.sqlite" + suffix, isDirectory: true))

        Migrator.removeDatabase(at: path)

        #expect(!entryExists(path.path), "the regular file at the path was not removed")
        #expect(
            directoryIsIntact(path.path + suffix),
            "removeDatabase changed the directory at the \(suffix) sibling or its inner file")
    }

    /// T6. A symbolic link to a directory that holds `inner`. `removeDatabase` unlinks the link
    /// and never follows it, so the directory it points at and its file stay where they are. The
    /// test runs twice: once with the link at the path itself, and once with the link at the
    /// `-journal` sibling of a regular file, where the regular file is removed.
    @Test("T6: removeDatabase unlinks a symbolic link to a directory without following it")
    func t06SymlinkToDirectoryIsUnlinkedNotFollowed() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plantDirectory(at: dir.appendingPathComponent("target", isDirectory: true))
        let target = dir.appendingPathComponent("target", isDirectory: true)

        // Case A: the link is the path itself.
        let linkAtPath = dir.appendingPathComponent("held.sqlite")
        try #require(symlink(target.path, linkAtPath.path) == 0, "symlink(2) must succeed")

        Migrator.removeDatabase(at: linkAtPath)

        #expect(!entryExists(linkAtPath.path), "the symbolic link at the path was not unlinked")
        #expect(directoryIsIntact(target.path), "removeDatabase followed the link at the path")

        // Case B: the link is the `-journal` sibling of a regular file.
        let regular = dir.appendingPathComponent("other.sqlite")
        try staleBytes.write(to: regular)
        let linkAtSibling = dir.appendingPathComponent("other.sqlite-journal")
        try #require(symlink(target.path, linkAtSibling.path) == 0, "symlink(2) must succeed")

        Migrator.removeDatabase(at: regular)

        #expect(!entryExists(regular.path), "the regular file at the path was not removed")
        #expect(!entryExists(linkAtSibling.path), "the symbolic link at the -journal sibling was not unlinked")
        #expect(directoryIsIntact(target.path), "removeDatabase followed the link at the -journal sibling")
    }
}
