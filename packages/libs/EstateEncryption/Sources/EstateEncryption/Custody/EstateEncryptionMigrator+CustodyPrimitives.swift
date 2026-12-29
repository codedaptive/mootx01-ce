import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// The production publish: a hard link of `temp` at `final`, which fails with
    /// EEXIST on any entry at `final`, a dangling symlink included. 0 or errno.
    static func linkNoReplace(_ temp: String, _ final: String) -> Int32 {
        linkat(AT_FDCWD, temp, AT_FDCWD, final, 0) == 0 ? 0 : errno
    }

    /// The production no-replace rename: `renamex_np` with RENAME_EXCL, which
    /// moves `temp` to `final` atomically and fails with EEXIST on any entry at
    /// `final`, a dangling symlink included (the link is not followed). 0 or errno.
    static func renameExclusive(_ temp: String, _ final: String) -> Int32 {
        renamex_np(temp, final, UInt32(RENAME_EXCL)) == 0 ? 0 : errno
    }

    /// True for the four errnos a hard link returns when the folder cannot take
    /// one: EPERM, EXDEV, ENOTSUP, EOPNOTSUPP. These, and only these, send
    /// `writeBackupRecordFile` on to its no-replace rename, and make
    /// `createKeyFile` refuse (a key file is only ever written by the link).
    /// Compared raw: on macOS ENOTSUP (45) and EOPNOTSUPP (102) differ, and on
    /// Linux both are 95, so no two of them are assumed distinct.
    static func linksUnsupported(_ code: Int32) -> Bool {
        code == EPERM || code == EXDEV || code == ENOTSUP || code == EOPNOTSUPP
    }

    /// True for the errnos a no-replace rename returns when the filesystem or
    /// kernel cannot do one: ENOTSUP, EOPNOTSUPP, EINVAL (flag not understood) and
    /// ENOSYS (call absent). `writeBackupRecordFile` refuses on these with
    /// `.noAtomicPublish`. Compared raw, as in `linksUnsupported`.
    static func renameUnsupported(_ code: Int32) -> Bool {
        code == ENOTSUP || code == EOPNOTSUPP || code == EINVAL || code == ENOSYS
    }

    /// fsync a folder so its entry changes reach stable storage. Returns 0 or
    /// the errno of the failed step.
    static func syncFolder(_ folder: URL) -> Int32 {
        let fd = open(folder.path, O_RDONLY)
        guard fd >= 0 else { return errno }
        // The close result is deliberately not observed: this is a read-only
        // descriptor on a directory, no bytes are written through it, and the fsync
        // result is what reports the sync. The Rust port does the same.
        defer { _ = close(fd) }
        return fsync(fd) == 0 ? 0 : errno
    }

    /// Sixteen lowercase hex digits from the platform CSPRNG, the random part of
    /// a temp name. Zero-padded so the width is always 16.
    static func randomHex16() -> String {
        var rng = SystemRandomNumberGenerator()
        let hex = String(UInt64.random(in: .min ... .max, using: &rng), radix: 16)
        return String(repeating: "0", count: 16 - hex.count) + hex
    }
}
#endif
