import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// Pin the mode, write every byte, flush, and close the staging temp it is
    /// given (backup record, key create or key repair). Owns `fd` and closes it on
    /// every path. Returns 0 or the errno of the first failed step.
    ///
    /// `closeFD` is the close step: it closes `fd` and returns 0 or an errno.
    /// Production takes the default, close(2). The tests pass a close that closes
    /// `fd` and then reports EIO, so the close gate runs inside this production
    /// staging. The `fill` seams of the staging callers default to
    /// `{ fillTemp($0, $1) }`.
    static func fillTemp(
        _ fd: Int32, _ bytes: Data,
        close closeFD: (Int32) -> Int32 = { Darwin.close($0) == 0 ? 0 : errno }
    ) -> Int32 {
        // The creating umask can only clear bits from 0600, which could leave the
        // file unreadable to its owner. Pin the mode exactly.
        var code: Int32 = fchmod(fd, 0o600) == 0 ? 0 : errno
        if code == 0 { code = writeAll(fd, bytes) }
        // Flush before the temp is published: every publish (link, no-replace
        // rename, repair's rename) follows this flush, so the published name never
        // shows bytes that are not on stable storage.
        if code == 0, fsync(fd) != 0 { code = errno }
        // close(2) can report a deferred write error; it counts only if nothing
        // failed earlier (the first error wins). The caller then publishes nothing.
        let closed = closeFD(fd)
        if closed != 0, code == 0 { code = closed }
        return code
    }

    /// Write every byte of `bytes` to `fd`, looping over short writes and EINTR.
    /// Returns 0 or the errno of the failed write.
    private static func writeAll(_ fd: Int32, _ bytes: Data) -> Int32 {
        var offset = 0
        while offset < bytes.count {
            let written = bytes.withUnsafeBytes { raw in
                write(fd, raw.baseAddress! + offset, bytes.count - offset)
            }
            if written < 0 {
                if errno == EINTR { continue }
                return errno
            }
            // A zero-byte write of a non-empty buffer makes no progress; report it
            // rather than spin.
            guard written > 0 else { return EIO }
            offset += written
        }
        return 0
    }
}
#endif
