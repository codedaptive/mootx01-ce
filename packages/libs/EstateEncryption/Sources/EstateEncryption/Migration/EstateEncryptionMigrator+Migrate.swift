import Foundation

extension EstateEncryptionMigrator {
    /// End-to-end migration for a plaintext estate at `estateURL`:
    /// stop daemon → clone → verify → swap (trashing the original) → restart,
    /// with `key`
    /// already provisioned by the caller (GeniusLocusKit's EstateOpenPosture owns key
    /// custody; this type never touches the Keychain). Throws on any
    /// failure that left the plaintext original in place; the error says so
    /// explicitly. A directory at any of `<estate>.encrypting`,
    /// `<estate>.encrypting-journal`, `<estate>.pre-encryption`,
    /// `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm` throws
    /// `MigrationError.encryptingPathIsDirectory` before the daemon is queried,
    /// and nothing is changed. `checkLinkedEngine` runs before that guard, as the first
    /// statement: a linked SQLite below `sqliteVersionFloor`, or one with no cipher,
    /// throws `sqliteVersionBelowFloor` or `cipherNotLinked` with nothing read, written,
    /// moved or removed, and the daemon is not queried. The check runs three times in one
    /// `migrate`: here, in `exportEncryptedCopy` and in `verifyEncryptedCopy`; the first run
    /// refuses a bad engine, so the inner runs only ever see one that passed.
    ///
    /// The returned `SwapOutcome` comes from `swapInEncryptedCopyReporting`: it
    /// reports the original and every sibling the swap moved aside. A retained
    /// original is reported in `untrashedOriginalPath`, not `trashedOriginalURL`
    /// (SPEC § 5.3, S-2a, S-3).
    ///
    /// The daemon stops BEFORE the export (M-1, I-5).
    /// Stopping only at swap time would leave a window where rows written
    /// after the copy was taken exist only in the original that goes to the
    /// Trash. With the daemon quiesced first, the encrypted copy is
    /// guaranteed complete relative to every write that ever committed.
    public static func migrate(
        estateURL: URL,
        key: Data,
        daemon: DaemonControl,
        trash: TrashItem = defaultTrash
    ) throws -> (counts: VerificationCounts, swap: SwapOutcome) {
        try checkLinkedEngine()
        let copy = estateURL.deletingLastPathComponent()
            .appendingPathComponent(estateURL.lastPathComponent + ".encrypting")
        // The encrypting-path directory guard. A directory at `<estate>.encrypting`,
        // `<estate>.encrypting-journal`, or one of the swap names `<estate>.pre-encryption`,
        // `<estate>.pre-encryption-wal` and `<estate>.pre-encryption-shm` is not a stale
        // file, and it is never deleted. The swap names are built the way `swapIntoPlace`
        // builds them, so the check and the swap name the same paths. The check reads with
        // `lstat`, so a symbolic link (even one to a directory) is not a directory here and
        // does not stop the migration. The removal unlinks a link at `<estate>.encrypting`
        // or its `-journal`, and the swap unlinks one at a swap name when it reaches that
        // name. The guard runs before the daemon is queried and before anything is removed,
        // so a refusal changes nothing. The five names are checked in that order, and the
        // first directory found is named. A swap name is checked whether or not the estate
        // has that sibling.
        let directory = estateURL.deletingLastPathComponent()
        let asideName = estateURL.lastPathComponent + ".pre-encryption"
        let swapPaths = [asideName, asideName + "-wal", asideName + "-shm"].map { name in
            directory.appendingPathComponent(name).path
        }
        for path in [copy.path, copy.path + "-journal"] + swapPaths {
            if entryFileType(atPath: path) == S_IFDIR {
                throw MigrationError.encryptingPathIsDirectory(path: path)
            }
        }
        // A stale copy from an interrupted earlier run is untrusted by
        // definition — regenerate rather than resume. `removeDatabase` clears the
        // export family's regular files, `-journal` included: the export refuses
        // any leftover sibling. A directory at `-wal` or `-shm` is left in place
        // by `removeDatabase`, and the export refuses it.
        removeDatabase(at: copy)

        // Quiesce FIRST, so nothing can write to the original once the
        // clone exists. Refusing to proceed when the daemon will not stop
        // is the safe direction: the estate itself is untouched, since the
        // only thing removed so far is the stale copy family above.
        let wasRunning = daemon.isRunning()
        if wasRunning, !daemon.stop() {
            throw MigrationError.swapFailed(
                detail: "the resident daemon would not stop; nothing was changed")
        }

        do {
            try exportEncryptedCopy(from: estateURL, to: copy, key: key)
            let counts = try verifyEncryptedCopy(
                original: estateURL, encryptedCopy: copy, key: key)
            let files = try swapInEncryptedCopyReporting(
                original: estateURL, encryptedCopy: copy, trash: trash)
            // Bring the daemon back over the encrypted estate. Failure here
            // is reported, never fatal: the migration itself has succeeded.
            let restarted = wasRunning ? daemon.start() : false
            return (counts, SwapOutcome(
                daemonWasRunning: wasRunning,
                daemonRestarted: restarted,
                trashedOriginalURL: files.trashedOriginalURL,
                untrashedOriginalPath: files.untrashedOriginalPath,
                siblings: files.siblings))
        } catch {
            // Every failure between stop and swap leaves the plaintext
            // original at the canonical path; put the daemon back over it.
            if wasRunning { _ = daemon.start() }
            throw error
        }
    }
}
