// SwapOutcomeTests+UnmovedAnswers.swift
//
// Swap outcome reporting when the seam's answer is not proof of a move. T7 covers a seam that
// answers with another spelling of a path it did not move. T8 covers a `-wal` that `stat` cannot
// follow (a symlink loop): the swap still finds it, moves it aside, and reports it. T9 covers a
// seam that answers with the canonical path of a file it did not move. T10 covers an `lstat` of
// the input path that fails with something other than ENOENT. The suite is described in
// SwapOutcomeTests.swift.
//
// Default lane: unfenced. Every test works in a fresh temporary directory and
// removes it on exit, pass or fail.

import Foundation
import SQLCipher
import EstateEncryption
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// Another spelling of the file `url` names inside `dir`:
/// `<dir>/../<dirName>/<name>`. The filesystem resolves it to the same entry,
/// but the string differs from `url.path`, so a comparison of `.path` text
/// does not see it as the input.
private func otherSpelling(of url: URL, in dir: URL) -> URL {
    URL(fileURLWithPath: dir.path + "/../" + dir.lastPathComponent + "/" + url.lastPathComponent)
}

extension SwapOutcomeTests {
    /// T7. The seam answers with another spelling of each path it is handed,
    /// and moves nothing. The spelling is a different string for the same file,
    /// so the answer is not "returned its input". Each file is still where the
    /// swap put it, so each is reported untrashed at its sidelined path, and no
    /// trashed URL is reported.
    @Test func respelledSeamAnswerForAnUnmovedFileReportsItUntrashed() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let fixture = try SwapFixture(in: dir, siblings: ["-wal", "-shm"])

        let respelling: Migrator.TrashItem = { url in
            let spelled = otherSpelling(of: url, in: dir)
            // Checked for every item the seam is handed, before it answers.
            #expect(spelled.path != url.path, "spelling \(spelled.path) equals \(url.path)")
            #expect(
                FileManager.default.fileExists(atPath: spelled.path),
                "spelling \(spelled.path) does not reach the file at \(url.path)")
            return spelled
        }

        let files = try Migrator.swapInEncryptedCopyReporting(
            original: fixture.original,
            encryptedCopy: fixture.encryptedCopy,
            trash: respelling)

        #expect(files.trashedOriginalURL == nil)
        #expect(files.untrashedOriginalPath == fixture.aside.path)
        #expect(files.siblings == [
            Migrator.SiblingOutcome(
                suffix: "-wal", trashedURL: nil, untrashedPath: fixture.sidelined("-wal")),
            Migrator.SiblingOutcome(
                suffix: "-shm", trashedURL: nil, untrashedPath: fixture.sidelined("-shm")),
        ])
        // The seam moved nothing: the original and both siblings are still at
        // their sidelined paths.
        #expect(FileManager.default.fileExists(atPath: fixture.aside.path))
        #expect(FileManager.default.fileExists(atPath: fixture.sidelined("-wal")))
        #expect(FileManager.default.fileExists(atPath: fixture.sidelined("-shm")))
    }

    /// T8. `<original>-wal` is a symbolic link that points to itself: a loop.
    /// `stat(2)` cannot follow it (ELOOP), so a `fileExists` check reports it
    /// absent, while `lstat(2)` finds the link itself. No `-shm` exists. The
    /// swap must find the link, move it aside, and report it under `siblings`:
    /// a sibling that cannot be stat'd is still a sibling. The retaining seam
    /// keeps it where the swap moved it.
    @Test func loopingWalSymlinkIsMovedAsideAndReportedUntrashed() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let fixture = try SwapFixture(in: dir, siblings: [])
        let walPath = fixture.original.path + "-wal"
        try #require(symlink(walPath, walPath) == 0, "symlink(2) must succeed")
        // Premise: the loop hides the link from stat but not from lstat.
        #expect(
            !FileManager.default.fileExists(atPath: walPath),
            "positive control: stat cannot follow the loop")
        #expect(lstatOutcome(walPath).result == 0, "positive control: lstat finds the link")

        let files = try Migrator.swapInEncryptedCopyReporting(
            original: fixture.original,
            encryptedCopy: fixture.encryptedCopy,
            trash: Migrator.retainOriginal)

        #expect(files.trashedOriginalURL == nil)
        #expect(files.untrashedOriginalPath == fixture.aside.path)
        #expect(files.siblings == [
            Migrator.SiblingOutcome(
                suffix: "-wal", trashedURL: nil, untrashedPath: fixture.sidelined("-wal")),
        ])
        // The link moved: it now sits at the aside name, and nothing is left at
        // the estate's sibling name.
        #expect(lstatOutcome(fixture.sidelined("-wal")).result == 0)
        let vacated = lstatOutcome(walPath)
        #expect(vacated.result == -1)
        #expect(vacated.error == ENOENT)
    }

    /// T9. The estate sits in a folder reached through a symbolic link, and the
    /// seam answers with the canonical path of each item it is handed
    /// (`realpath(3)`), moving nothing. The canonical path names the same file
    /// as a different string, so the answer is not "returned its input". Each
    /// file is still at its sidelined path, so each is reported untrashed there,
    /// and no trashed URL is reported.
    @Test func canonicalizingSeamAnswerForAnUnmovedFileReportsItUntrashed() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let real = dir.appendingPathComponent("real", isDirectory: true)
        try FileManager.default.createDirectory(at: real, withIntermediateDirectories: true)
        let linked = dir.appendingPathComponent("linked", isDirectory: true)
        try #require(symlink(real.path, linked.path) == 0, "symlink(2) must succeed")
        let fixture = try SwapFixture(in: linked, siblings: ["-wal", "-shm"])

        let canonicalizing: Migrator.TrashItem = { url in
            guard let resolved = realpath(url.path, nil) else { throw SeamRefused() }
            defer { free(resolved) }
            let canonical = URL(fileURLWithPath: String(cString: resolved))
            // Premise, checked for every item before the seam answers: the
            // canonical spelling differs from the input as `.path` text.
            #expect(canonical.path != url.path, "canonical \(canonical.path) equals \(url.path)")
            return canonical
        }

        let files = try Migrator.swapInEncryptedCopyReporting(
            original: fixture.original,
            encryptedCopy: fixture.encryptedCopy,
            trash: canonicalizing)

        #expect(files.trashedOriginalURL == nil)
        #expect(files.untrashedOriginalPath == fixture.aside.path)
        #expect(files.siblings == [
            Migrator.SiblingOutcome(
                suffix: "-wal", trashedURL: nil, untrashedPath: fixture.sidelined("-wal")),
            Migrator.SiblingOutcome(
                suffix: "-shm", trashedURL: nil, untrashedPath: fixture.sidelined("-shm")),
        ])
        #expect(FileManager.default.fileExists(atPath: fixture.aside.path))
        #expect(FileManager.default.fileExists(atPath: fixture.sidelined("-wal")))
        #expect(FileManager.default.fileExists(atPath: fixture.sidelined("-shm")))
    }

    /// T10. The seam answers with another URL, and the `lstat` of the input
    /// path fails with something other than ENOENT. The seam removes search
    /// permission from the folder that holds the estate (mode 000) and moves
    /// nothing, so the `lstat` fails with EACCES. The move cannot be proved, so
    /// the original is reported untrashed at its input path. Skipped under
    /// euid 0, where mode 000 denies nothing and the `lstat` succeeds.
    @Test(.enabled(if: geteuid() != 0, "mode 000 does not deny root (euid 0)"))
    func lstatFailureOtherThanNotFoundReportsUntrashed() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let estateDir = dir.appendingPathComponent("estate", isDirectory: true)
        try FileManager.default.createDirectory(at: estateDir, withIntermediateDirectories: true)
        // Restores the mode before the scratch directory is removed.
        defer { chmod(estateDir.path, 0o755) }
        let fixture = try SwapFixture(in: estateDir, siblings: [])
        let elsewhere = dir.appendingPathComponent("elsewhere")

        let denying: Migrator.TrashItem = { url in
            guard chmod(estateDir.path, 0o000) == 0 else { throw SeamRefused() }
            // Premise: the lstat the swap makes next fails, and not with ENOENT.
            let probe = lstatOutcome(url.path)
            #expect(probe.result == -1, "lstat must fail under mode 000")
            #expect(probe.error != ENOENT, "premise: errno \(probe.error)")
            return elsewhere
        }

        let result = Result {
            try Migrator.swapInEncryptedCopyReporting(
                original: fixture.original,
                encryptedCopy: fixture.encryptedCopy,
                trash: denying)
        }
        chmod(estateDir.path, 0o755)
        let files = try result.get()

        #expect(files.trashedOriginalURL == nil)
        #expect(files.untrashedOriginalPath == fixture.aside.path)
        #expect(files.siblings == [])
        #expect(FileManager.default.fileExists(atPath: fixture.aside.path))
    }
}
