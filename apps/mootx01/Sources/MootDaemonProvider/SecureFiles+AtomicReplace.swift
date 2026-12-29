import Foundation

extension SecureFiles {

    /// Durable atomic replace: write to a temp sibling, `fsync` the file,
    /// `rename(2)` over the destination, then `fsync` the directory. The
    /// destination is either the old bytes or the new bytes — never a torn
    /// intermediate.
    public static func atomicReplace(_ data: Data, at url: URL) throws {
        let directory = url.deletingLastPathComponent()
        let temp = directory.appendingPathComponent(
            ".\(url.lastPathComponent).tmp-\(UUID().uuidString)"
        )
        // O_EXCL: the temp name is fresh; anything already there is an attack
        // or a bug, and either refuses.
        let fd = try openValidated(temp, flags: O_WRONLY | O_EXCL, create: true)
        var cleanupTemp = true
        defer {
            if cleanupTemp { unlink(temp.path) }
        }
        // Writes and fsync retry EINTR (a signal is not a data fault) and
        // every other error still refuses — aligned with the streaming
        // primitives in `SecureFiles+Streaming.swift` so all production durable writes share one posture.
        let bytes = [UInt8](data)
        do {
            try writeFully(fd, bytes, bytes.count)
        } catch {
            close(fd)
            throw error
        }
        var syncResult = fsync(fd)
        while syncResult != 0 && errno == EINTR { syncResult = fsync(fd) }
        guard syncResult == 0 else {
            close(fd)
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        close(fd)
        guard rename(temp.path, url.path) == 0 else {
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        cleanupTemp = false
        // fsync the directory so the rename itself is durable — CHECKED, not
        // best-effort: this function's contract is durability, so a parent
        // that cannot be opened or synced is a failure, not a silent pass.
        try fsyncParentDirectory(of: url)
    }
}
