import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// What `lstat` found at a path. The entry itself is classified; a
    /// symbolic link is never followed to its target.
    enum KeyPathKind: Equatable {
        case absent
        case regular
        /// `kind` is the K-3 wire string: "symbolic link", "directory", "other".
        case occupied(kind: String)
    }

    /// `lstat` the entry at `url`: its kind, or the `errno` of a failure
    /// other than ENOENT. ENOENT is the only "absent"; anything else (EACCES
    /// on a parent, ENOTDIR) is a reason the caller must fix, never a licence
    /// to create.
    static func lstatKind(_ url: URL) -> Result<KeyPathKind, POSIXError> {
        var info = stat()
        guard lstat(url.path, &info) == 0 else {
            let code = errno
            if code == ENOENT { return .success(.absent) }
            return .failure(POSIXError(POSIXErrorCode(rawValue: code) ?? .EIO))
        }
        switch info.st_mode & S_IFMT {
        case S_IFREG: return .success(.regular)
        case S_IFLNK: return .success(.occupied(kind: "symbolic link"))
        case S_IFDIR: return .success(.occupied(kind: "directory"))
        default: return .success(.occupied(kind: "other"))
        }
    }

    /// `lstatKind`, with a failure thrown as `installKeyUnavailable`
    /// ("inspect: <os>").
    static func classifyKeyPath(_ url: URL) throws -> KeyPathKind {
        switch lstatKind(url) {
        case .success(let kind):
            return kind
        case .failure(let error):
            throw MigrationError.installKeyUnavailable(
                path: url.path, detail: "inspect: \(osErrorText(error))")
        }
    }

    /// True when any entry (of any kind, links not followed) is at `url`.
    static func entryExists(_ url: URL) throws -> Bool {
        try classifyKeyPath(url) != .absent
    }
}
#endif
