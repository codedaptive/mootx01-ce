// SwapSeamTests.swift
//
// Failure-injection gates for the swap seam `swapIntoPlace(original:encryptedCopy:ops:)`
// (work order ee-swap-unwind-parity). They are the Swift twins of the Rust gates in
// `rust/src/swap_seam_tests.rs`, and run on every platform: plain byte files in a
// temporary directory, no SQLite. Each test's `SwapOps` delegates to `.system` except
// for the calls it names. The fault seam fails every listed rename and every removal of
// its listed path, so one test can fail several calls. The canonical watch observes
// each rename onto the canonical path.
//
// The canonical-watch test is in SwapSeamTests+CanonicalWatch.swift. The estate fixture, its
// bytes, the scratch directory and the byte reader come from the EstateEncryptionTestSupport
// target.
//
// Default lane: unfenced. Every test works in a fresh temporary directory and removes it
// on exit, pass or fail.

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// Whether any directory entry exists at `url`, a link included. `lstat(2)` does not
/// follow a final symbolic link, so a link is seen as the entry it is.
private func seamPresent(_ url: URL) -> Bool {
    var info = stat()
    return lstat(url.path, &info) == 0
}

/// Runs a swap that must throw `MigrationError.swapFailed` and returns that error's
/// detail. Any other outcome records an Issue and returns nil, so the caller's exact
/// comparison fails as well.
private func seamSwapFailedDetail<T>(_ swap: () throws -> T) -> String? {
    do {
        _ = try swap()
        Issue.record("expected swapFailed, but the swap returned normally")
    } catch Migrator.MigrationError.swapFailed(detail: let detail) {
        return detail
    } catch {
        Issue.record("expected swapFailed, got \(error)")
    }
    return nil
}

/// One rename the fault seam refuses: `from` onto `to` returns `code` instead of renaming.
private struct SeamRenameFault: Sendable {
    let from: String
    let to: String
    let code: Int32
}

/// `.system` with failures injected. A rename whose source and destination match an
/// entry of `renames` returns that entry's errno. An `unlink` of `unlinkPath` returns
/// `unlinkCode`. Every other call goes through `.system` unchanged.
private func seamFaultOps(
    renames: [SeamRenameFault] = [],
    unlinkPath: String? = nil,
    unlinkCode: Int32 = 0
) -> Migrator.SwapOps {
    let system = Migrator.SwapOps.system
    return Migrator.SwapOps(
        rename: { from, to in
            if let fault = renames.first(where: { $0.from == from && $0.to == to }) {
                return fault.code
            }
            return system.rename(from, to)
        },
        link: system.link,
        unlink: { path in
            if path == unlinkPath { return unlinkCode }
            return system.unlink(path)
        })
}

@Suite("Swap seam unwind parity")
struct SwapSeamTests {
    /// An injected step-3 failure with a complete unwind leaves the original at the
    /// canonical path, byte-identical, with both siblings at their names. The aside
    /// link and the encrypted copy are gone, and the detail is the cause alone.
    @Test("Step-3 rename fails: the original stays byte-identical at the canonical path, the unwind completes")
    func step3RenameFailureLeavesTheOriginalByteIdenticalAtTheCanonicalPath() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swap-seam")
        defer { try? FileManager.default.removeItem(at: dir) }
        let e = try SeamEstate(in: dir)
        let ops = seamFaultOps(renames: [
            SeamRenameFault(from: e.copy.path, to: e.original.path, code: EIO),
        ])

        let detail = seamSwapFailedDetail {
            try Migrator.swapIntoPlace(original: e.original, encryptedCopy: e.copy, ops: ops)
        }

        let eio = Migrator.osErrorText(code: EIO)
        #expect(detail == "rename onto \(e.original.path) failed: \(eio)")
        #expect(seamBytes(e.original) == seamOriginalBytes, "the original at the canonical path")
        #expect(seamBytes(e.wal) == seamWalBytes, "the -wal back at its name")
        #expect(seamBytes(e.shm) == seamShmBytes, "the -shm back at its name")
        #expect(!seamPresent(e.aside), "the aside link is removed once the unwind completes")
        #expect(!seamPresent(e.copy), "the encrypted copy is removed")
    }

    /// A failed move-back of a sidelined sibling keeps the aside link and that sibling
    /// where they are. The detail names both paths and the error. The sibling that did
    /// move back is at its canonical name, and the original is intact.
    @Test("A failed sibling move-back keeps the aside and the sidelined sibling, and names both")
    func failedSiblingMoveBackKeepsTheAsideAndTheSidelinedSiblingAndNamesThem() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swap-seam")
        defer { try? FileManager.default.removeItem(at: dir) }
        let e = try SeamEstate(in: dir)
        let sidelinedWal = e.sidelined("-wal")
        let ops = seamFaultOps(renames: [
            SeamRenameFault(from: e.copy.path, to: e.original.path, code: EIO),
            SeamRenameFault(from: sidelinedWal.path, to: e.wal.path, code: EACCES),
        ])

        let detail = seamSwapFailedDetail {
            try Migrator.swapIntoPlace(original: e.original, encryptedCopy: e.copy, ops: ops)
        }

        let eio = Migrator.osErrorText(code: EIO)
        let eacces = Migrator.osErrorText(code: EACCES)
        let expected = "rename onto \(e.original.path) failed: \(eio)"
            + "; the unwind did not complete: could not move \(sidelinedWal.path) back to \(e.wal.path): \(eacces)"
            + "; kept on disk: \(e.aside.path), \(sidelinedWal.path)"
        #expect(detail == expected)
        #expect(seamBytes(e.aside) == seamOriginalBytes, "the aside holds the original")
        #expect(seamBytes(sidelinedWal) == seamWalBytes, "the sidelined -wal holds its bytes")
        #expect(seamBytes(e.original) == seamOriginalBytes, "the canonical original is intact")
        #expect(seamBytes(e.shm) == seamShmBytes, "the -shm, which did move back, is at its name")
    }

    /// A failed removal of the encrypted copy is reported by its path, and the aside
    /// link stays on disk because the unwind did not complete. The canonical original
    /// is intact.
    @Test("A failed copy removal is reported by path, and the aside link is kept")
    func failedCopyRemovalIsReportedAndKeepsTheAside() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swap-seam")
        defer { try? FileManager.default.removeItem(at: dir) }
        let e = try SeamEstate(in: dir)
        let ops = seamFaultOps(
            renames: [SeamRenameFault(from: e.copy.path, to: e.original.path, code: EIO)],
            unlinkPath: e.copy.path,
            unlinkCode: EBUSY)

        let detail = seamSwapFailedDetail {
            try Migrator.swapIntoPlace(original: e.original, encryptedCopy: e.copy, ops: ops)
        }

        let eio = Migrator.osErrorText(code: EIO)
        let ebusy = Migrator.osErrorText(code: EBUSY)
        let expected = "rename onto \(e.original.path) failed: \(eio)"
            + "; the unwind did not complete: could not remove the encrypted copy \(e.copy.path): \(ebusy)"
            + "; kept on disk: \(e.aside.path)"
        #expect(detail == expected)
        #expect(seamBytes(e.aside) == seamOriginalBytes, "the aside holds the original")
        #expect(seamBytes(e.original) == seamOriginalBytes, "the canonical original is intact")
        #expect(seamBytes(e.wal) == seamWalBytes, "the -wal moved back")
        #expect(seamBytes(e.shm) == seamShmBytes, "the -shm moved back")
        #expect(seamBytes(e.copy) == seamCopyBytes, "the copy the failed removal left in place")
    }

    /// A failed removal of the aside link, after the step-3 rename has failed, leaves
    /// the unwind incomplete. The detail names the aside as kept, and the aside still
    /// holds the original. The canonical path holds the original, the siblings are
    /// back at their names, and the encrypted copy is gone.
    @Test("A failed aside removal is reported by path, and the aside link is kept")
    func failedAsideRemovalIsReportedAndKeepsTheAside() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swap-seam")
        defer { try? FileManager.default.removeItem(at: dir) }
        let e = try SeamEstate(in: dir)
        let ops = seamFaultOps(
            renames: [SeamRenameFault(from: e.copy.path, to: e.original.path, code: EIO)],
            unlinkPath: e.aside.path,
            unlinkCode: EPERM)

        let detail = seamSwapFailedDetail {
            try Migrator.swapIntoPlace(original: e.original, encryptedCopy: e.copy, ops: ops)
        }

        let eio = Migrator.osErrorText(code: EIO)
        let eperm = Migrator.osErrorText(code: EPERM)
        let expected = "rename onto \(e.original.path) failed: \(eio)"
            + "; the unwind did not complete: could not remove the aside link \(e.aside.path): \(eperm)"
            + "; kept on disk: \(e.aside.path)"
        #expect(detail == expected)
        #expect(seamBytes(e.aside) == seamOriginalBytes, "the aside holds the original")
        #expect(seamBytes(e.original) == seamOriginalBytes, "the canonical original is intact")
        #expect(seamBytes(e.wal) == seamWalBytes, "the -wal moved back")
        #expect(seamBytes(e.shm) == seamShmBytes, "the -shm moved back")
        #expect(!seamPresent(e.copy), "the encrypted copy is removed")
    }
}
