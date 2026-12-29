import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// The lowest name by raw name bytes, other than `db.key`, in `directory`
    /// (R-45). A directory that does not exist holds nothing. A listing that
    /// fails for any other reason is `installKeyUnavailable` naming the
    /// directory, so a removal never proceeds on a directory it could not
    /// read. `readdir` is used rather than `FileManager` so the failure carries
    /// the OS's `errno` text (`osErrorText`).
    static func firstEntryOtherThanKey(in directory: URL) throws -> String? {
        guard let stream = opendir(directory.path) else {
            let code = errno
            if code == ENOENT { return nil }
            throw MigrationError.installKeyUnavailable(
                path: directory.path,
                detail: "list the key directory: \(osErrorText(code: code))")
        }
        defer { closedir(stream) }
        var lowest: [UInt8]?
        while true {
            errno = 0
            guard let entry = readdir(stream) else {
                let code = errno
                if code != 0 {
                    throw MigrationError.installKeyUnavailable(
                        path: directory.path,
                        detail: "list the key directory: \(osErrorText(code: code))")
                }
                break
            }
            let name: [UInt8] = withUnsafeBytes(of: entry.pointee.d_name) { raw in
                // `d_name` is NUL-terminated on every platform (`d_namlen`
                // is Darwin only).
                Array(raw.prefix(while: { $0 != 0 }))
            }
            if name == [0x2E] || name == [0x2E, 0x2E] { continue }
            if name == Array(installKeyFileName.utf8) { continue }
            // Compared as bytes: Swift `String <` is not byte order.
            if lowest.map({ name.lexicographicallyPrecedes($0) }) ?? true {
                lowest = name
            }
        }
        return lowest.map { String(decoding: $0, as: UTF8.self) }
    }

    /// `unlink` the entry at `url` (a link itself, never its target). Returns
    /// nil on success or when nothing is there, otherwise the `errno`.
    static func unlinkErrno(_ url: URL) -> Int32? {
        guard unlink(url.path) != 0 else { return nil }
        let code = errno
        return code == ENOENT ? nil : code
    }
}
#endif
