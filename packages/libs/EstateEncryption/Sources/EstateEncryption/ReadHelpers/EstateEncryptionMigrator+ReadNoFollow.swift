import Foundation

extension EstateEncryptionMigrator {
    /// `errno` as text: "<strerror> (os error <code>)".
    static func osErrorText(code: Int32) -> String {
        "\(String(cString: strerror(code))) (os error \(code))"
    }

    /// The OS error text for a thrown error: a POSIX error (or a Foundation
    /// error wrapping one, as `FileManager` throws) as `osErrorText(code:)`,
    /// anything else as its localized description.
    static func osErrorText(_ error: Error) -> String {
        let ns = error as NSError
        if ns.domain == NSPOSIXErrorDomain {
            return osErrorText(code: Int32(truncatingIfNeeded: ns.code))
        }
        if let underlying = ns.userInfo[NSUnderlyingErrorKey] as? NSError,
            underlying.domain == NSPOSIXErrorDomain
        {
            return osErrorText(code: Int32(truncatingIfNeeded: underlying.code))
        }
        return error.localizedDescription
    }

    /// Read a whole regular file with `O_NOFOLLOW`, so a link at the last path
    /// component is refused by the kernel (ELOOP) rather than read through,
    /// and `O_NONBLOCK`, so a FIFO swapped in at the path fails the check
    /// below instead of blocking the open until a writer appears. The flags
    /// are `keyFileOpenFlags`, which also carries `O_CLOEXEC`, so the
    /// descriptor is not inherited by a child process. After the open, the
    /// opened file (fstat) must be a regular file and the one the path names
    /// now (lstat), same device and inode; anything else throws
    /// `EntryChanged`. Five callers map every failure to their own result: the
    /// key reads (`readKeyFile` and `readInstallKey`) report an unreadable key
    /// file, `loadOrCreateInstallKey` reports `installKeyUnavailable` with a
    /// "read: " detail, `readBackupRecord` reports the backup record unusable
    /// (`InstallKeyPhrase.recordUnreadable`), and the R-78 manifest read
    /// (`manifestRecordsEncrypted`) reports `ManifestUnreadable`. At most
    /// `limit` bytes are read; the default reads the whole file.
    static func readNoFollow(_ url: URL, atMost limit: Int = .max) throws -> Data {
        let fd = open(url.path, keyFileOpenFlags)
        guard fd >= 0 else {
            throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
        }
        let handle = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
        var opened = stat()
        var named = stat()
        guard fstat(fd, &opened) == 0, lstat(url.path, &named) == 0 else {
            throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
        }
        guard (opened.st_mode & S_IFMT) == S_IFREG,
            (named.st_mode & S_IFMT) == S_IFREG,
            opened.st_dev == named.st_dev,
            opened.st_ino == named.st_ino
        else {
            throw EntryChanged()
        }
        guard limit < .max else { return try handle.readToEnd() ?? Data() }
        return try handle.read(upToCount: limit) ?? Data()
    }

    /// The entry at a key or record path was not the regular file that was
    /// opened. `osErrorText` renders it through `localizedDescription`, so the
    /// detail is this fixed text (K-7 text parity).
    struct EntryChanged: LocalizedError {
        var errorDescription: String? {
            "the entry changed while it was opened; links are not followed"
        }
    }
}
