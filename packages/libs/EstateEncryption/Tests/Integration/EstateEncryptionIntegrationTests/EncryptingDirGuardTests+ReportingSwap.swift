// EncryptingDirGuardTests+ReportingSwap.swift
//
// The reporting swap called directly with an entry at a swap name: a directory fails the swap
// and is kept (W1), a regular file is removed and the swap lands (W2), and a symbolic link to a
// directory is unlinked, not followed (W3). Integration group; the suite and the swap's rules
// are described in EncryptingDirGuardTests.swift.

import EstateEncryption
import EstateEncryptionTestSupport
import Foundation
import Testing

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// True when `path` is a real directory by lstat that has no entries.
private func isEmptyRealDirectory(_ path: String) -> Bool {
    guard isRealDirectory(path) else { return false }
    return (try? FileManager.default.contentsOfDirectory(atPath: path))?.isEmpty == true
}

/// The detail the reporting swap gives when a directory at `<estate><suffix>` stops it, as a prefix.
/// `.pre-encryption` is the hard link's name, so the link fails and the detail carries the OS error
/// after the prefix. `.pre-encryption-wal` and `.pre-encryption-shm` are the sidelined names, which
/// step 1 checks in `-wal`, then `-shm` order before probing or moving that suffix's sibling. The
/// swap refuses with the whole cause, naming that sidelined path and carrying no OS error text;
/// S-1 moves back any earlier sibling already moved. Nil for any other suffix.
private func swapFailurePrefix(forSuffix suffix: String, in dir: URL) -> String? {
    switch suffix {
    case ".pre-encryption":
        return "could not link the original aside:"
    case ".pre-encryption-wal", ".pre-encryption-shm":
        return sidelinedDirectoryCause(forSuffix: suffix, in: dir)
    default:
        return nil
    }
}

/// The bytes a regular file at `<estate><suffix>` holds after a successful swap: the original for
/// the aside name, and the sibling's bytes for each sidelined name. Nil for any other suffix.
private func displacedBytes(forSuffix suffix: String) -> Data? {
    switch suffix {
    case ".pre-encryption":
        return originalBytes
    case ".pre-encryption-wal":
        return walSiblingBytes
    case ".pre-encryption-shm":
        return shmSiblingBytes
    default:
        return nil
    }
}

/// The shapes W1 runs. Each plants a real directory at `<estate><suffix>`. The first three leave
/// the original and both siblings regular, except that the directory at a sidelined name holds an
/// inner file. The last two make the `-wal` or `-shm` sibling a real directory with an inner file,
/// and leave an empty directory at its sidelined name. `rename(2)` accepts a directory onto an
/// empty directory, so those two are the shapes where the swap would replace an inode unless it
/// refuses first.
enum W1Shape: CaseIterable, Sendable {
    case directoryAtAsideName
    case directoryAtWalName
    case directoryAtShmName
    case directoryWalOntoEmptyTarget
    case directoryShmOntoEmptyTarget

    /// The swap name the directory is planted at.
    var suffix: String {
        switch self {
        case .directoryAtAsideName:
            return ".pre-encryption"
        case .directoryAtWalName, .directoryWalOntoEmptyTarget:
            return ".pre-encryption-wal"
        case .directoryAtShmName, .directoryShmOntoEmptyTarget:
            return ".pre-encryption-shm"
        }
    }

    /// True when the directory planted at the swap name is empty.
    var targetIsEmpty: Bool {
        switch self {
        case .directoryWalOntoEmptyTarget, .directoryShmOntoEmptyTarget:
            return true
        default:
            return false
        }
    }

    /// The `-wal` or `-shm` sibling that is a real directory with an inner file, or nil when both
    /// siblings are regular files.
    var directorySibling: String? {
        switch self {
        case .directoryWalOntoEmptyTarget:
            return "-wal"
        case .directoryShmOntoEmptyTarget:
            return "-shm"
        default:
            return nil
        }
    }
}

extension EncryptingDirGuardTests {
    /// W1. The reporting swap called directly, with a real directory at `<estate><suffix>`. The
    /// original is a regular file, and so are the `-wal` and `-shm` siblings, except where the shape
    /// makes one of them a directory with an inner file. The swap cannot link the original onto a
    /// directory, so a directory at the aside name fails the link. For a directory at a sidelined
    /// name, step 1 refuses before probing or moving that suffix's sibling, with the cause
    /// `could not clear <sidelined>: it is a directory` and no OS error text (R-243). S-1 moves back
    /// any earlier sibling already moved. The two empty-target shapes would move a directory onto an
    /// empty one, which `rename(2)` accepts by replacing that inode, so the refusal must come before
    /// the move. Each failure unwinds and
    /// throws `swapFailed`. In every shape the swap name keeps its inode and contents, the original
    /// is at the canonical path, each sibling is at its own name, the encrypted copy is gone, and
    /// the trash seam is never called.
    @Test(
        "W1: a directory at a swap name fails the reporting swap and is kept",
        arguments: W1Shape.allCases)
    func w1DirectoryAtSwapNameFailsTheReportingSwapAndIsKept(shape: W1Shape) throws {
        let suffix = shape.suffix
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        let wal = dir.appendingPathComponent(estateName + "-wal")
        let shm = dir.appendingPathComponent(estateName + "-shm")
        try plantSwapFixture(in: dir)
        if let siblingSuffix = shape.directorySibling {
            let sibling = dir.appendingPathComponent(estateName + siblingSuffix)
            try FileManager.default.removeItem(at: sibling)
            try plantDirectory(at: dir.appendingPathComponent(sibling.lastPathComponent, isDirectory: true))
        }
        let swapName = dir.appendingPathComponent(estateName + suffix)
        if shape.targetIsEmpty {
            try FileManager.default.createDirectory(at: swapName, withIntermediateDirectories: false)
        } else {
            try plantDirectory(at: dir.appendingPathComponent(swapName.lastPathComponent, isDirectory: true))
        }
        let inodeBefore = try #require(lstatInode(swapName.path), "no directory at \(suffix)")
        let trash = TrashRecorder()

        let error = #expect(throws: MigrationError.self) {
            _ = try Migrator.swapInEncryptedCopyReporting(
                original: estate, encryptedCopy: copy, trash: trash.control)
        }
        let failure = try #require(error, "the swap did not fail with a directory at \(suffix)")
        guard case let .swapFailed(detail) = failure else {
            Issue.record("expected swapFailed, got \(failure)")
            return
        }
        let prefix = try #require(
            swapFailurePrefix(forSuffix: suffix, in: dir), "no expected detail for \(suffix)")
        #expect(detail.hasPrefix(prefix), "the detail was: \(detail)")
        #expect(
            !detail.contains("the unwind did not complete"),
            "the unwind did not complete: \(detail)")
        if suffix != ".pre-encryption" {
            #expect(
                detail == prefix,
                "the cause for a directory at \(suffix) carries more than the pinned text: \(detail)")
        }
        #expect(
            lstatInode(swapName.path) == inodeBefore,
            "the directory at \(suffix) was replaced by another entry")
        if shape.targetIsEmpty {
            #expect(
                isEmptyRealDirectory(swapName.path),
                "the empty directory at \(suffix) was filled or replaced")
        } else {
            #expect(
                directoryIsIntact(swapName.path),
                "the directory at \(suffix) or its inner file changed")
        }
        #expect(
            regularFileHoldsBytes(estate.path, originalBytes),
            "the canonical path does not hold the original")
        if shape.directorySibling == "-wal" {
            #expect(directoryIsIntact(wal.path), "the -wal directory or its inner file changed")
        } else {
            #expect(
                regularFileHoldsBytes(wal.path, walSiblingBytes),
                "the -wal sibling is not back at its name")
        }
        if shape.directorySibling == "-shm" {
            #expect(directoryIsIntact(shm.path), "the -shm directory or its inner file changed")
        } else {
            #expect(
                regularFileHoldsBytes(shm.path, shmSiblingBytes),
                "the -shm sibling is not back at its name")
        }
        #expect(!entryExists(copy.path), "the encrypted copy was left at \(copy.path)")
        #expect(trash.recordedPaths.isEmpty, "the trash seam was called for \(trash.recordedPaths)")
    }

    /// W2. The same fixture, with a regular file holding `staleBytes` at `<estate><suffix>`. The
    /// pre-clean removes that file and the swap lands. The canonical path holds the encrypted copy.
    /// The swap name holds what the swap set aside: the original for the aside name, and the
    /// sibling's bytes for each sidelined name. The stale bytes are gone from it, and both siblings
    /// have left the canonical name.
    @Test(
        "W2: a regular file at a swap name is removed and the swap lands",
        arguments: swapNameSuffixes)
    func w2RegularFileAtSwapNameIsRemovedAndTheSwapLands(suffix: String) throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        let wal = dir.appendingPathComponent(estateName + "-wal")
        let shm = dir.appendingPathComponent(estateName + "-shm")
        try plantSwapFixture(in: dir)
        let swapName = dir.appendingPathComponent(estateName + suffix)
        try staleBytes.write(to: swapName)
        let displaced = try #require(displacedBytes(forSuffix: suffix), "no displaced bytes for \(suffix)")

        _ = try Migrator.swapInEncryptedCopyReporting(
            original: estate, encryptedCopy: copy, trash: Migrator.retainOriginal)

        #expect(
            regularFileHoldsBytes(estate.path, encryptedCopyBytes),
            "the canonical path does not hold the encrypted copy")
        #expect(
            regularFileHoldsBytes(swapName.path, displaced),
            "the name at \(suffix) does not hold the bytes the swap set aside, or the stale bytes survived")
        #expect(!entryExists(wal.path), "the -wal sibling was left beside the encrypted estate")
        #expect(!entryExists(shm.path), "the -shm sibling was left beside the encrypted estate")
        #expect(!entryExists(copy.path), "an encrypted copy entry was left behind after the swap")
    }

    /// W3. A symbolic link at `<estate><suffix>` to a real directory outside the estate's folder that
    /// holds a known file. The swap unlinks the link and never follows it. The directory and its file
    /// stay where they were, and the swap name is now a regular file (by lstat, not a link) holding
    /// the displaced bytes.
    @Test(
        "W3: a symbolic link to a directory at a swap name is unlinked, not followed",
        arguments: swapNameSuffixes)
    func w3SymlinkToDirectoryAtSwapNameIsUnlinkedNotFollowed(suffix: String) throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let outside = try makeOutsideTarget()
        defer { try? FileManager.default.removeItem(at: outside.root) }
        let estate = dir.appendingPathComponent(estateName)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        try plantSwapFixture(in: dir)
        let swapName = dir.appendingPathComponent(estateName + suffix)
        let displaced = try #require(displacedBytes(forSuffix: suffix), "no displaced bytes for \(suffix)")
        try #require(symlink(outside.target.path, swapName.path) == 0, "symlink(2) must succeed")

        _ = try Migrator.swapInEncryptedCopyReporting(
            original: estate, encryptedCopy: copy, trash: Migrator.retainOriginal)

        #expect(
            directoryIsIntact(outside.target.path),
            "the directory the link at \(suffix) pointed at, or its file, changed")
        #expect(
            regularFileHoldsBytes(swapName.path, displaced),
            "the name at \(suffix) is not a regular file holding the displaced bytes")
        #expect(
            regularFileHoldsBytes(estate.path, encryptedCopyBytes),
            "the canonical path does not hold the encrypted copy")
    }
}
