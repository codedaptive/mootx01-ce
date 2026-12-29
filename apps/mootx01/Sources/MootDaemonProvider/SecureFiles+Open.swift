import Foundation

extension SecureFiles {

    /// Open `url` with `O_NOFOLLOW|O_CLOEXEC` (plus `flags`), optionally
    /// creating it 0o600, then validate: parent owned by the effective uid
    /// with no group/other write; `fstat` reports a regular file with
    /// `st_nlink == 1`.
    ///
    /// The parent checks run BEFORE the open so a create never lands a file
    /// in a directory another principal could rewrite; the fstat checks run
    /// on the DESCRIPTOR so nothing can be swapped between check and use
    /// (the same descriptor check the one-use journal reads use).
    ///
    /// - Returns: The validated file descriptor. The caller owns and closes it.
    /// - Throws: `DaemonProviderError.hygieneViolation` naming the violated
    ///   invariant.
    public static func openValidated(
        _ url: URL, flags: Int32, create: Bool
    ) throws -> Int32 {
        guard let fd = try openValidatedCore(url, flags: flags, create: create, missingIsNil: false) else {
            // Unreachable: missingIsNil=false never returns nil.
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        return fd
    }

    /// `openValidated` for READ paths that must distinguish genuine absence:
    /// returns `nil` on ENOENT and applies the FULL hygiene matrix to
    /// everything that exists. One-use and monotonic records need this shape —
    /// only true absence may answer "no record"; every other fault refuses.
    public static func openValidatedIfExists(
        _ url: URL, flags: Int32
    ) throws -> Int32? {
        try openValidatedCore(url, flags: flags, create: false, missingIsNil: true)
    }

    private static func openValidatedCore(
        _ url: URL, flags: Int32, create: Bool, missingIsNil: Bool
    ) throws -> Int32? {
        let parent = url.deletingLastPathComponent()
        var parentStatus = stat()
        guard lstat(parent.path, &parentStatus) == 0,
              (parentStatus.st_mode & S_IFMT) == S_IFDIR else {
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        guard parentStatus.st_uid == geteuid() else {
            throw DaemonProviderError.hygieneViolation(.foreignOwner)
        }
        guard parentStatus.st_mode & 0o022 == 0 else {
            throw DaemonProviderError.hygieneViolation(.permissiveMode)
        }

        var openFlags = flags | O_NOFOLLOW | O_CLOEXEC
        if create { openFlags |= O_CREAT }
        let fd = open(url.path, openFlags, 0o600)
        guard fd >= 0 else {
            // O_NOFOLLOW refuses a symlink terminal component with ELOOP.
            if errno == ELOOP { throw DaemonProviderError.hygieneViolation(.symlink) }
            // Genuine absence is an answer only on read paths that asked for
            // it (one-use and monotonic records); everywhere else it refuses.
            if errno == ENOENT && missingIsNil { return nil }
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        var status = stat()
        guard fstat(fd, &status) == 0 else {
            close(fd)
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        guard (status.st_mode & S_IFMT) == S_IFREG else {
            close(fd)
            throw DaemonProviderError.hygieneViolation(.notRegularFile)
        }
        guard status.st_nlink == 1 else {
            close(fd)
            throw DaemonProviderError.hygieneViolation(.hardLink)
        }
        return fd
    }
}
