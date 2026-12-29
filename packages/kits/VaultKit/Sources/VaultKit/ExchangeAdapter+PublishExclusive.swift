import Foundation

extension ExchangeAdapter {
    /// Publish the finished stage file at `url` without ever replacing an
    /// entry already there.
    ///
    /// `link` hard-links `stage` to `url`; it returns 0 or the `errno` of the
    /// failure, and is a parameter so tests can stand in for a filesystem
    /// without hard links. On success the stage name is unlinked (a failure
    /// there is ignored: the export is already published). `EEXIST`, whatever
    /// kind of entry is at `url`, throws `VaultKitError.exportTargetExists`
    /// and nothing is written or replaced.
    ///
    /// `EPERM`, `ENOTSUP`, `EOPNOTSUPP` and `ENOSYS` are the errnos a filesystem
    /// without hard links (FAT, exFAT, some SMB shares) answers with, and they
    /// are taken to mean that. Then `url` is created with
    /// `O_CREAT | O_EXCL | O_NOFOLLOW` at mode `0o600` and `data` is written,
    /// fsynced and closed; an entry at `url` throws `exportTargetExists`, and a
    /// write failure unlinks the file this call created before throwing. The
    /// stage is unlinked after, failure ignored. Any other failure throws its
    /// `POSIXError`. On a throw the stage is left for the caller to remove.
    static func publishExclusive(
        _ data: Data,
        stage: URL,
        to url: URL,
        link: (String, String) -> Int32 = hardLink
    ) throws {
        let code = link(stage.path, url.path)
        if code == 0 {
            unlink(stage.path)
            return
        }
        if code == EEXIST { throw VaultKitError.exportTargetExists(url.path) }
        // ENOTSUP and EOPNOTSUPP share a value on Linux, so a list, not a switch.
        guard [EPERM, ENOTSUP, EOPNOTSUPP, ENOSYS].contains(code) else { throw systemError(code) }
        try createExclusive(data, at: url)
        unlink(stage.path)
    }

    /// Create `url` exclusively, owner-only, and write all of `data` to it.
    /// A failed write unlinks the new file before the error is thrown.
    private static func createExclusive(_ data: Data, at url: URL) throws {
        let fd = open(url.path, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0o600)
        guard fd >= 0 else {
            let code = errno
            if code == EEXIST { throw VaultKitError.exportTargetExists(url.path) }
            throw systemError(code)
        }
        do {
            try writeSyncAndClose(data, to: fd)
        } catch {
            unlink(url.path)
            throw error
        }
    }

    /// `link(2)`: 0 on success, otherwise the failure's `errno`.
    private static func hardLink(_ source: String, _ destination: String) -> Int32 {
        link(source, destination) == 0 ? 0 : errno
    }
}
