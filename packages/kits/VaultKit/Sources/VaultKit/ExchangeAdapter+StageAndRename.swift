import Foundation

extension ExchangeAdapter {
    /// Write `data` to a stage file in `url`'s directory, then publish it at
    /// `url` with `publishExclusive(_:stage:to:link:)`, which hard-links it and
    /// never replaces an entry already at `url`.
    ///
    /// The stage is `<filename>.<UUID>.tmp`, created with `O_CREAT | O_EXCL |
    /// O_NOFOLLOW` and mode `0o600`: a link or file already at that name makes
    /// `open` fail instead of being followed or reused. The bytes are written,
    /// fsynced and closed before publishing, so a hard-linked `url` only ever
    /// names a whole, owner-only file. Any entry at `url` (symbolic link, live
    /// or broken, file, directory) throws `VaultKitError.exportTargetExists`;
    /// a link is not followed and stays. On a filesystem without hard
    /// links, `url` is created exclusively and written directly. A failed
    /// system call throws its `POSIXError`. Once the stage exists, any failure
    /// unlinks it; an unlink failure is ignored so the original error is the
    /// one thrown.
    static func stageAndRename(_ data: Data, to url: URL) throws {
        let stage = url.deletingLastPathComponent()
            .appendingPathComponent("\(url.lastPathComponent).\(UUID().uuidString).tmp")
        let fd = open(stage.path, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0o600)
        guard fd >= 0 else { throw systemError() }
        do {
            try writeSyncAndClose(data, to: fd)
            try refuseSymbolicLink(at: url)
            try publishExclusive(data, stage: stage, to: url)
        } catch {
            unlink(stage.path)
            throw error
        }
    }

    /// Throw `VaultKitError.exportTargetExists` when `url` is a symbolic link,
    /// live or broken. `lstat` does not follow the link; nothing at `url` is
    /// not a failure.
    private static func refuseSymbolicLink(at url: URL) throws {
        var info = stat()
        guard lstat(url.path, &info) == 0 else {
            if errno == ENOENT { return }
            throw systemError()
        }
        if info.st_mode & S_IFMT == S_IFLNK {
            throw VaultKitError.exportTargetExists(url.path)
        }
    }
}
