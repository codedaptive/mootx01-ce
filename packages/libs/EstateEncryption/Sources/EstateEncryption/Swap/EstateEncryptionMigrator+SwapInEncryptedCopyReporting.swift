import Foundation

extension EstateEncryptionMigrator {
    /// Hands one sidelined file to the trash seam and classifies the seam's
    /// answer under the three rules of `swapInEncryptedCopyReporting` (SPEC
    /// § 5.3, step 4). It never throws: a seam that throws leaves the file in
    /// place, and the file's path is what gets reported (the error text is not).
    ///
    /// Why rule 3 checks the disk: the seam's answer is a claim, not proof. A
    /// URL can name the same file in another spelling, or name a file that
    /// never moved. Reporting that URL as trashed would tell the caller a
    /// plaintext file is gone while it still sits beside the estate. The only
    /// proof of a move is that the sidelined path no longer exists.
    private static func classifyTrashResult(
        of sidelined: URL,
        trash: TrashItem
    ) -> (trashedURL: URL?, untrashedPath: String?) {
        do {
            let dest = try trash(sidelined)
            // Rule 2. A seam that returns its input has retained the file where
            // it is. Compared as `.path` text, the same form the reported path takes.
            if dest.path == sidelined.path {
                return (trashedURL: nil, untrashedPath: sidelined.path)
            }
            // Rule 3. `lstat` does not follow links, so a link the move carried
            // is seen as the entry it is, even when it dangles or loops. errno is
            // read on the next line, before anything else can change it.
            var info = stat()
            if lstat(sidelined.path, &info) == 0 {
                // Still at the sidelined path: the seam answered Ok and did not move it.
                return (trashedURL: nil, untrashedPath: sidelined.path)
            }
            let code = errno
            if code == ENOENT {
                return (trashedURL: dest, untrashedPath: nil)
            }
            // Any other lstat failure: the move cannot be proved. Report the
            // file where the swap left it, the same fail-safe as a throwing seam.
            return (trashedURL: nil, untrashedPath: sidelined.path)
        } catch {
            return (trashedURL: nil, untrashedPath: sidelined.path)
        }
    }

    /// Swap the verified encrypted copy onto the canonical estate path and
    /// move the plaintext original and each sidelined sibling to the Trash,
    /// reporting where every file ended up.
    ///
    /// FILE WORK ONLY: the caller (`migrate`) owns the daemon lifecycle and
    /// has already stopped it — before the export, so no write can land in
    /// the original after the copy was taken.
    ///
    /// Sequence, chosen so the canonical path holds a complete, openable
    /// estate at every instant — including across a crash of this process:
    ///
    ///   1. for `-wal` then `-shm`, refuse a directory at the sidelined name,
    ///      then unlink any other entry there, whether or not the original has
    ///      that sibling (R-213, R-243, § 7). Probe the original's sibling and
    ///      move it aside if present: it belongs to the plaintext file and must
    ///      never sit next to the encrypted one. A sibling of any type, a
    ///      directory included, is moved and never removed.
    ///   2. HARD-LINK the original to an aside name — the original's bytes
    ///      now have two directory entries, so step 3 can atomically replace
    ///      the canonical entry without ever orphaning the plaintext data
    ///   3. `rename()` the encrypted copy onto the canonical path (atomic
    ///      replace; the path stays constant for the launchd plist and every
    ///      client config)
    ///   4. hand the aside original, then each sibling moved aside, to the
    ///      trash seam, and classify each answer as below
    ///
    /// Steps 1–3 are `swapIntoPlace`. A failure in 1–3 unwinds before it throws:
    /// each sidelined sibling moves back, and the encrypted copy is removed, with
    /// every step attempted. A step-3 failure leaves the canonical path holding the
    /// original. A failed unwind step is named in the `swapFailed` detail, which
    /// also lists the plaintext paths it kept on disk.
    ///
    /// Step 4 never throws. A failure to trash a file is reported, not thrown:
    /// the encrypted estate is already in place and working. Each file is
    /// classified by the seam's answer:
    ///
    ///   - the seam throws: the file stays beside the estate, untrashed at its
    ///     sidelined path
    ///   - the seam returns its input: the file stays beside the estate,
    ///     untrashed at its sidelined path
    ///   - the seam returns any other URL: the sidelined path is checked with
    ///     `lstat`, which does not follow links. Not found: the file moved, and
    ///     it is trashed at the returned URL. Still there, or any other `lstat`
    ///     failure: untrashed at its sidelined path
    ///
    /// The `lstat` check exists because the seam's answer is a claim, not
    /// proof. A URL can name the same file in another spelling, or name a file
    /// that never moved. Only the sidelined path being absent shows the move.
    ///
    /// The aside original is classified first. Each sibling moved aside is then
    /// classified whatever that answer was, so a refused original does not keep
    /// its siblings from reaching the seam. A retained file is reported as
    /// untrashed, not trashed, so the outcome says which happened (SPEC § 5.3,
    /// S-2a, S-3). Every file reported here, trashed or kept, still holds
    /// plaintext, so the caller's success message must say so (S-4).
    public static func swapInEncryptedCopyReporting(
        original: URL,
        encryptedCopy: URL,
        trash: TrashItem = defaultTrash
    ) throws -> SwapFiles {
        let (aside, movedSiblings) = try swapIntoPlace(
            original: original, encryptedCopy: encryptedCopy)

        // 4. Trash the plaintext original first, then each sidelined sibling.
        //    The trashed copy is STILL UNENCRYPTED: the caller's success
        //    message must say so, so emptying the Trash reads as the final
        //    step of the migration and not optional cleanup.
        let asideOutcome = classifyTrashResult(of: aside, trash: trash)
        let siblingOutcomes = movedSiblings.map { sibling -> SiblingOutcome in
            let outcome = classifyTrashResult(of: sibling.to, trash: trash)
            return SiblingOutcome(
                suffix: sibling.suffix,
                trashedURL: outcome.trashedURL,
                untrashedPath: outcome.untrashedPath)
        }
        return SwapFiles(
            trashedOriginalURL: asideOutcome.trashedURL,
            untrashedOriginalPath: asideOutcome.untrashedPath,
            siblings: siblingOutcomes)
    }
}
