// Over 150 lines: it holds one function the conversion moves whole, without splitting it.

import Foundation

extension EstateEncryptionMigrator {
    /// Steps 1–3 of the swap, used by `swapInEncryptedCopyReporting`: sideline
    /// the siblings, hard-link the original aside, and rename the copy onto the
    /// canonical path. Returns the aside path and the siblings moved aside, in
    /// moved order.
    ///
    /// The moves, the link, the pre-clean removals, and every unwind step go
    /// through `ops`. The sibling probe and the sidelined-name probe call the
    /// filesystem directly, with `lstat`. For each suffix, step 1 refuses a directory
    /// at the sidelined name before the sibling probe, unlink, or move, whether or
    /// not the sibling exists.
    ///
    /// A failure in steps 1–3 unwinds, then throws `MigrationError.swapFailed`.
    /// The detail is the cause alone when every unwind step completes. When an
    /// unwind step fails, the detail also names that step and lists the plaintext
    /// paths still on disk: the aside link, when it stayed, then each sibling that
    /// did not move back. A failure in step 3 leaves the canonical path holding
    /// the original, because the rename did not land. The full sequence, with
    /// step 4, is documented on `swapInEncryptedCopyReporting`.
    static func swapIntoPlace(
        original: URL,
        encryptedCopy: URL,
        ops: SwapOps = .system
    ) throws -> (aside: URL, movedSiblings: [(suffix: String, from: URL, to: URL)]) {
        let dir = original.deletingLastPathComponent()
        let asideName = original.lastPathComponent + ".pre-encryption"
        let aside = dir.appendingPathComponent(asideName)

        // Unwinds a swap that failed with `cause`, then returns the `swapFailed`
        // error for it. Each sidelined sibling moves back, in reverse move order.
        // The encrypted copy and its `-wal`, `-shm` and `-journal` are removed,
        // with ENOENT counted as removed. The aside link is removed only when
        // `linked` and no earlier unwind step failed. Every step is attempted.
        // The detail is `cause` alone when no step failed. Otherwise it also names
        // each failed step and the plaintext paths still on disk: the aside link,
        // when it stayed, then each sibling that did not move back.
        func unwindFailedSwap(
            _ cause: String,
            movedSiblings: [(suffix: String, from: URL, to: URL)],
            linked: Bool
        ) -> MigrationError {
            var failures: [String] = []
            var stuck = [Bool](repeating: false, count: movedSiblings.count)
            for (index, pair) in movedSiblings.enumerated().reversed() {
                let code = ops.rename(pair.to.path, pair.from.path)
                if code != 0 {
                    failures.append(
                        "could not move \(pair.to.path) back to \(pair.from.path): "
                            + osErrorText(code: code))
                    stuck[index] = true
                }
            }

            let copyDir = encryptedCopy.deletingLastPathComponent()
            let copyPaths = [encryptedCopy] + ["-wal", "-shm", "-journal"].map { suffix in
                copyDir.appendingPathComponent(encryptedCopy.lastPathComponent + suffix)
            }
            for path in copyPaths {
                let code = ops.unlink(path.path)
                if code != 0 && code != ENOENT {
                    failures.append(
                        "could not remove the encrypted copy \(path.path): "
                            + osErrorText(code: code))
                }
            }

            var kept: [String] = []
            if linked {
                // The aside link goes only when nothing above failed. Otherwise it
                // stays, with the siblings that did not move back.
                var removed = false
                if failures.isEmpty {
                    let code = ops.unlink(aside.path)
                    if code == 0 || code == ENOENT {
                        removed = true
                    } else {
                        failures.append(
                            "could not remove the aside link \(aside.path): "
                                + osErrorText(code: code))
                    }
                }
                if !removed { kept.append(aside.path) }
            }
            for (index, pair) in movedSiblings.enumerated() where stuck[index] {
                kept.append(pair.to.path)
            }

            guard !failures.isEmpty else { return MigrationError.swapFailed(detail: cause) }
            let failed = failures.joined(separator: "; ")
            let keptText = kept.isEmpty ? "none" : kept.joined(separator: ", ")
            return MigrationError.swapFailed(
                detail: "\(cause); the unwind did not complete: \(failed); "
                    + "kept on disk: \(keptText)")
        }

        // 1. Plaintext siblings aside, -wal then -shm. For each suffix, check and
        //    clear the sidelined name before probing the estate's sibling, whether
        //    or not that sibling exists (R-213, R-243, § 7).
        //    A sibling of any type, a directory included, is moved and never removed.
        //    Moving it lets an unwind put it back exactly as found.
        var movedSiblings: [(suffix: String, from: URL, to: URL)] = []
        for suffix in ["-wal", "-shm"] {
            let sidelined = dir.appendingPathComponent(asideName + suffix)
            // Refuse a directory before the unlink and rename: `rename(2)` can replace
            // an empty directory with another directory. The refusal unwinds earlier moves.
            if entryFileType(atPath: sidelined.path) == S_IFDIR {
                throw unwindFailedSwap(
                    "could not clear \(sidelined.path): it is a directory",
                    movedSiblings: movedSiblings, linked: false)
            }
            // Clear a stale file or symbolic link, discarding the result (§ 7).
            // `unlink` removes the entry itself and never follows a link. A file an
            // earlier failed swap left here is safe to remove (R-213): it holds no row
            // the canonical file lacks.
            _ = ops.unlink(sidelined.path)

            // Probe with lstat, not FileManager.fileExists: fileExists follows links
            // and reports every failure as absence, so a dangling or looping link
            // sibling would be skipped and left beside the encrypted estate. Only
            // ENOENT means there is nothing to move. Any other failure counts as
            // present, and a move that then fails takes the unwind below.
            let sibling = dir.appendingPathComponent(original.lastPathComponent + suffix)
            var probe = stat()
            let probed = lstat(sibling.path, &probe)
            if probed != 0 && errno == ENOENT { continue }
            let code = ops.rename(sibling.path, sidelined.path)
            if code != 0 {
                throw unwindFailedSwap(
                    "could not set aside \(sibling.path): \(osErrorText(code: code))",
                    movedSiblings: movedSiblings, linked: false)
            }
            movedSiblings.append((suffix: suffix, from: sibling, to: sidelined))
        }

        // 2. Second directory entry for the original's bytes. After this,
        //    replacing the canonical entry cannot orphan the plaintext data.
        //    The pre-clean clears a stale aside from an earlier swap, and its result
        //    is discarded. `unlink` removes a regular file or a symbolic link itself
        //    and never follows a link. A directory is refused and stays in place, so
        //    the link fails with EEXIST, the swap takes the "could not link the
        //    original aside" path, and the unwind leaves the directory where it is.
        //    A stale file an earlier failed swap left here is safe to remove (R-213),
        //    for the reason given at step 1.
        _ = ops.unlink(aside.path)
        let linkCode = ops.link(original.path, aside.path)
        if linkCode != 0 {
            throw unwindFailedSwap(
                "could not link the original aside: \(osErrorText(code: linkCode))",
                movedSiblings: movedSiblings, linked: false)
        }

        // 3. The swap itself. rename(2) atomically replaces the canonical entry.
        //    FileManager.moveItem refuses an existing destination, so the call
        //    goes through `ops` directly.
        let swapCode = ops.rename(encryptedCopy.path, original.path)
        if swapCode != 0 {
            throw unwindFailedSwap(
                "rename onto \(original.path) failed: \(osErrorText(code: swapCode))",
                movedSiblings: movedSiblings, linked: true)
        }

        return (aside: aside, movedSiblings: movedSiblings)
    }
}
