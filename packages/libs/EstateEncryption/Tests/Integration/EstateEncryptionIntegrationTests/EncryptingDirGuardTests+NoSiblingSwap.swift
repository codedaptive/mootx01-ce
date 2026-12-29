// EncryptingDirGuardTests+NoSiblingSwap.swift
//
// R-243 item 4: the reporting swap checks the sidelined name whether or not the estate has that
// `-wal` or `-shm` sibling. A directory there fails the swap, a stale file there is removed, and a
// directory at the estate's own `-wal` is moved and reported as kept. Integration group; the
// suite and the swap's rules are described in EncryptingDirGuardTests.swift.

import EstateEncryption
import EstateEncryptionTestSupport
import Foundation
import Testing

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

extension EncryptingDirGuardTests {
    /// The `-wal` or `-shm` sibling the R-243 no-sibling tests leave in place: the one that is not
    /// `siblingSuffix`.
    private static func otherSibling(than siblingSuffix: String) -> String {
        siblingSuffix == "-wal" ? "-shm" : "-wal"
    }

    /// R-243 item 4, first case, the no-sibling twin of W1. The estate has no `<estate><siblingSuffix>`
    /// (the other sibling is present), and a real directory holding `inner` sits at the sidelined
    /// name `<estate>.pre-encryption<siblingSuffix>`. The reporting swap, called directly with a
    /// retaining seam, must still check that name: step 1 looks at the sidelined name before it
    /// probes the sibling, so a missing sibling does not let the directory go unexamined. The swap
    /// throws `swapFailed` whose detail is exactly `could not clear <sidelined>: it is a directory`,
    /// with no OS error text, so the two ports print the same bytes. The unwind completes. The
    /// directory keeps its inode and its contents, the original is byte-identical at the canonical
    /// path, the other sibling is at its own name (for `-shm`, the `-wal` moved first and is back),
    /// the sibling that never existed is not created, the aside link and the encrypted copy are
    /// gone, and the trash seam is never called.
    @Test(
        "R-243: a directory at the sidelined name fails the reporting swap when the estate has no such sibling",
        arguments: ["-wal", "-shm"])
    func noSiblingDirectoryAtSidelinedNameFailsTheReportingSwap(siblingSuffix: String) throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        let aside = dir.appendingPathComponent(estateName + ".pre-encryption")
        let absentSibling = dir.appendingPathComponent(estateName + siblingSuffix)
        let otherSuffix = Self.otherSibling(than: siblingSuffix)
        let otherSibling = dir.appendingPathComponent(estateName + otherSuffix)
        let otherSidelined = dir.appendingPathComponent(estateName + ".pre-encryption" + otherSuffix)
        let otherBytes = siblingSuffix == "-wal" ? shmSiblingBytes : walSiblingBytes
        try plantSwapFixture(in: dir)
        try FileManager.default.removeItem(at: absentSibling)
        let sidelinedSuffix = ".pre-encryption" + siblingSuffix
        let sidelined = dir.appendingPathComponent(estateName + sidelinedSuffix)
        try plantDirectory(at: dir.appendingPathComponent(sidelined.lastPathComponent, isDirectory: true))
        let inodeBefore = try #require(lstatInode(sidelined.path), "no directory at \(sidelinedSuffix)")
        let trash = TrashRecorder()

        let error = #expect(throws: MigrationError.self) {
            _ = try Migrator.swapInEncryptedCopyReporting(
                original: estate, encryptedCopy: copy, trash: trash.control)
        }
        let failure = try #require(
            error, "the swap did not fail with a directory at \(sidelinedSuffix) and no sibling")
        guard case let .swapFailed(detail) = failure else {
            Issue.record("expected swapFailed, got \(failure)")
            return
        }
        #expect(
            detail == sidelinedDirectoryCause(forSuffix: sidelinedSuffix, in: dir),
            "the detail was: \(detail)")
        #expect(
            lstatInode(sidelined.path) == inodeBefore,
            "the directory at \(sidelinedSuffix) was replaced by another entry")
        #expect(
            directoryIsIntact(sidelined.path),
            "the directory at \(sidelinedSuffix) or its inner file changed")
        #expect(
            regularFileHoldsBytes(estate.path, originalBytes),
            "the canonical path does not hold the original")
        #expect(
            regularFileHoldsBytes(otherSibling.path, otherBytes),
            "the \(otherSuffix) sibling is not at its own name")
        #expect(
            !entryExists(otherSidelined.path),
            "the \(otherSuffix) sibling was left at its sidelined name")
        #expect(!entryExists(absentSibling.path), "the swap created \(absentSibling.path)")
        #expect(!entryExists(aside.path), "the aside link was left at \(aside.path)")
        #expect(!entryExists(copy.path), "the encrypted copy was left at \(copy.path)")
        #expect(trash.recordedPaths.isEmpty, "the trash seam was called for \(trash.recordedPaths)")
    }

    /// R-243 item 4, second case, the no-sibling twin of W2. The estate has no
    /// `<estate><siblingSuffix>` (the other sibling is present), and a regular file holding
    /// `staleBytes` sits at the sidelined name `<estate>.pre-encryption<siblingSuffix>`, as an
    /// earlier failed swap leaves it. Step 1 clears the sidelined name first, whether or not the
    /// estate has that sibling (R-213 item 3), so the reporting swap succeeds and lstat finds
    /// nothing at the sidelined name afterwards (ENOENT). The encrypted copy is at the canonical
    /// path, the sibling that never existed is not reported or created, and the seam is never handed
    /// the stale file's path.
    @Test(
        "R-243: a stale file at the sidelined name is removed by a swap when the estate has no such sibling",
        arguments: ["-wal", "-shm"])
    func noSiblingStaleFileAtSidelinedNameIsRemovedBySwap(siblingSuffix: String) throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        let absentSibling = dir.appendingPathComponent(estateName + siblingSuffix)
        let otherSuffix = Self.otherSibling(than: siblingSuffix)
        try plantSwapFixture(in: dir)
        try FileManager.default.removeItem(at: absentSibling)
        let sidelined = dir.appendingPathComponent(estateName + ".pre-encryption" + siblingSuffix)
        try staleBytes.write(to: sidelined)
        let trash = TrashRecorder()

        let files = try Migrator.swapInEncryptedCopyReporting(
            original: estate, encryptedCopy: copy, trash: trash.control)

        #expect(
            lstatOutcome(sidelined.path).error == ENOENT,
            "the stale file at \(sidelined.lastPathComponent) survived the swap")
        #expect(
            regularFileHoldsBytes(estate.path, encryptedCopyBytes),
            "the canonical path does not hold the encrypted copy")
        #expect(!entryExists(absentSibling.path), "the swap created \(absentSibling.path)")
        #expect(
            files.siblings.map(\.suffix) == [otherSuffix],
            "the swap reported siblings \(files.siblings.map(\.suffix))")
        #expect(
            !trash.recordedPaths.contains(sidelined.path),
            "the seam was handed the cleared name: \(trash.recordedPaths)")
        #expect(!entryExists(copy.path), "an encrypted copy entry was left behind after the swap")
    }

    /// R-243 item 4, third case, and item 3. A real directory holding `inner` sits at the estate's
    /// own `-wal`, and nothing is at the sidelined name `<estate>.pre-encryption-wal`. A directory
    /// there is a sibling under step 1's lstat rule: it is moved, never removed. With the retaining
    /// seam, the swap succeeds, the directory and its contents end at `<estate>.pre-encryption-wal`
    /// with the same inode, nothing is left at the estate's `-wal`, and the outcome's `siblings`
    /// reports it as kept (`untrashedPath` is the sidelined path, `trashedURL` is nil). The seam is
    /// handed that path. The test guards the rule that the pre-clean must not remove a
    /// directory at the estate's own sibling name.
    @Test("R-243: a directory at the estate's own -wal is moved and reported as kept")
    func directoryAtEstateWalIsMovedAndReportedKept() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        let aside = dir.appendingPathComponent(estateName + ".pre-encryption")
        let wal = dir.appendingPathComponent(estateName + "-wal")
        let sidelinedWal = dir.appendingPathComponent(estateName + ".pre-encryption-wal")
        let sidelinedShm = dir.appendingPathComponent(estateName + ".pre-encryption-shm")
        try plantSwapFixture(in: dir)
        try FileManager.default.removeItem(at: wal)
        try plantDirectory(at: dir.appendingPathComponent(wal.lastPathComponent, isDirectory: true))
        let inodeBefore = try #require(lstatInode(wal.path), "no directory at the -wal sibling")
        try #require(!entryExists(sidelinedWal.path), "the fixture has an entry at the sidelined -wal")
        let trash = TrashRecorder()

        let files = try Migrator.swapInEncryptedCopyReporting(
            original: estate, encryptedCopy: copy, trash: trash.control)

        #expect(
            directoryIsIntact(sidelinedWal.path),
            "the directory at the sidelined -wal, or its inner file, changed or is missing")
        #expect(
            lstatInode(sidelinedWal.path) == inodeBefore,
            "the sidelined -wal is not the directory the estate had")
        #expect(!entryExists(wal.path), "the directory was left at the estate's -wal")
        #expect(
            files.siblings.map(\.suffix) == ["-wal", "-shm"],
            "the swap reported siblings \(files.siblings.map(\.suffix))")
        let walOutcome = try #require(files.siblings.first(where: { $0.suffix == "-wal" }))
        #expect(walOutcome.trashedURL == nil, "the -wal directory was reported as trashed")
        #expect(
            walOutcome.untrashedPath == sidelinedWal.path,
            "the -wal directory was reported at \(String(describing: walOutcome.untrashedPath))")
        #expect(
            trash.recordedPaths.contains(sidelinedWal.path),
            "the seam was not handed the directory: \(trash.recordedPaths)")
        #expect(
            regularFileHoldsBytes(sidelinedShm.path, shmSiblingBytes),
            "the -shm sibling is not at its sidelined name")
        #expect(
            regularFileHoldsBytes(aside.path, originalBytes),
            "the aside name does not hold the original")
        #expect(
            regularFileHoldsBytes(estate.path, encryptedCopyBytes),
            "the canonical path does not hold the encrypted copy")
    }
}
