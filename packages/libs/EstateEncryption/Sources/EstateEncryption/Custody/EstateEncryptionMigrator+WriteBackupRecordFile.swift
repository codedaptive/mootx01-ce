import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// The outcome of `writeBackupRecordFile`. `.exists` and `.noAtomicPublish`
    /// leave nothing new at the record name. `.failed` leaves nothing new there
    /// when the failure came before the publish (staging, link or rename); when
    /// it came after (the temp's unlink or the folder fsync), the complete new
    /// record is in place.
    enum BackupFileOutcome: Equatable {
        /// The record was published as a new entry and the folder fsynced.
        case written
        /// An entry already holds the record name, and is not touched. All eight
        /// temp names taken is reported the same way (so `installKeyExists`
        /// through `writeBackupRecord`); the Rust port returns the same outcome.
        case exists
        /// The link was refused as unsupported and the no-replace rename was too;
        /// carries the rename's errno. Nothing was written at the record name.
        case noAtomicPublish(Int32)
        /// Any other failure; carries the errno of the step that failed. Before
        /// the publish nothing new is at the record name; after it, the record
        /// is complete and stays.
        case failed(Int32)
    }

    /// Publish `bytes` as the record `recordName` in `folder`, as a NEW entry
    /// only, and never written in place: the record name shows either nothing or
    /// the whole record.
    ///
    /// 1. Stage: the bytes go to a temp sibling `.<record>.<16 hex>.tmp`, created
    ///    `O_CREAT | O_EXCL | O_NOFOLLOW`, 0600; a taken name is retried, eight
    ///    attempts in all, and exhaustion is `.exists`. `fill(fd, bytes)` pins the
    ///    mode, writes, fsyncs and closes, and its close(2) result is observed: a
    ///    close error is `.failed`, and nothing is published.
    /// 2. Link: `publish(temp, final)` makes the record name a second link to the
    ///    temp. A link fails on ANY entry at that name, a dangling symlink
    ///    included, so a record is never replaced or followed. Success unlinks the
    ///    temp and fsyncs the folder; EEXIST is `.exists`.
    /// 3. Rename: a link refused as unsupported (EPERM, EXDEV, ENOTSUP or
    ///    EOPNOTSUPP; see `linksUnsupported`) is followed by one
    ///    `renameNoReplace(temp, final)`, which moves the temp to the record name
    ///    atomically and refuses any entry there. Success consumes the temp (no
    ///    unlink) and fsyncs the folder; EEXIST is `.exists`; ENOTSUP, EOPNOTSUPP,
    ///    EINVAL or ENOSYS (compared raw) mean the folder offers no atomic
    ///    no-replace publish at all: `.noAtomicPublish(errno)`, and the write
    ///    refuses rather than write the record in place.
    /// 4. Any other errno of the link or the rename is `.failed(errno)`.
    ///
    /// Every failure before the publish unlinks this write's temp, if one was
    /// made, best effort: the error that stopped the write is the one returned,
    /// and the record name is left as found (`.exists` from the link or the
    /// rename keeps the entry there). After a publish the temp is not unlinked
    /// again: after the link its one unlink has run, and after the rename its
    /// name is consumed and is never unlinked, a failed folder fsync included.
    /// A failed unlink of the temp after the link, or a failed folder fsync
    /// after either publish, is `.failed`, and the complete record stays.
    ///
    /// `fill`, `publish` and `renameNoReplace` are the seams the tests use to
    /// observe the temp and force a staging, link or rename failure; each returns
    /// 0 or an errno, and `fill` owns `fd` and closes it. `tempSuffix` gives the
    /// 16-hex-digit random part of each temp name, called once per attempt; the
    /// tests pass a fixed suffix whose temp name they planted, to drive every
    /// attempt into EEXIST. Production takes the defaults: `fillTemp`, the hard
    /// link, `renamex_np(RENAME_EXCL)` and `randomHex16` (the platform CSPRNG).
    static func writeBackupRecordFile(
        _ bytes: Data, inFolder folder: URL, recordName: String,
        fill: (Int32, Data) -> Int32 = { fillTemp($0, $1) },
        publish: (String, String) -> Int32 = linkNoReplace,
        renameNoReplace: (String, String) -> Int32 = renameExclusive,
        tempSuffix: () -> String = { randomHex16() }
    ) -> BackupFileOutcome {
        let finalPath = folder.appendingPathComponent(recordName).path
        // The leading dot keeps a temp out of the record-name space: a record name
        // is 16 lowercase hex digits with no dot, so no temp can ever be one.
        var tempPath = ""
        var fd: Int32 = -1
        for _ in 0..<8 {
            tempPath = folder.appendingPathComponent(
                ".\(recordName).\(tempSuffix()).tmp").path
            // O_EXCL: the temp name is fresh. O_NOFOLLOW: it is never a link elsewhere.
            fd = open(tempPath, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW, 0o600)
            if fd >= 0 { break }
            let code = errno
            if code != EEXIST { return .failed(code) }
        }
        // All eight suffixes taken: reported like a record collision (`.exists`,
        // so `installKeyExists`), as the Rust port reports it.
        guard fd >= 0 else { return .exists }

        // On a failure from here up to the publish the temp is unlinked, best
        // effort, and the failure is the outcome returned. After the publish it
        // is not: the link path unlinks it once below, and the rename consumes it.
        func discardTemp(_ outcome: BackupFileOutcome) -> BackupFileOutcome {
            _ = unlink(tempPath)
            return outcome
        }

        let filled = fill(fd, bytes)
        guard filled == 0 else { return discardTemp(.failed(filled)) }

        let linked = publish(tempPath, finalPath)
        if linked == 0 {
            // The record name is a second link to the temp; drop the temp's name.
            guard unlink(tempPath) == 0 else { return .failed(errno) }
        } else if linked == EEXIST {
            return discardTemp(.exists)
        } else if linksUnsupported(linked) {
            let renamed = renameNoReplace(tempPath, finalPath)
            if renamed == EEXIST { return discardTemp(.exists) }
            if renameUnsupported(renamed) { return discardTemp(.noAtomicPublish(renamed)) }
            guard renamed == 0 else { return discardTemp(.failed(renamed)) }
            // The rename consumed the temp name; there is nothing to unlink.
        } else {
            return discardTemp(.failed(linked))
        }
        let synced = syncFolder(folder)
        return synced == 0 ? .written : .failed(synced)
    }
}
#endif
