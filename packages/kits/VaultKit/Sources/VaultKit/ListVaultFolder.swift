import Foundation

/// Every entry of `folder` except `.` and `..`, each typed by an `fstatat`
/// relative to the folder that does not follow links.
///
/// The listing reads a duplicate of the folder's descriptor (`fdopendir`
/// takes ownership of the descriptor it is given), so the handle stays open
/// for the opens that follow; the stream is closed on every path.
///
/// Errors: a failed `dup`, `fdopendir` or `readdir` throws its `POSIXError`.
func listVaultFolder(_ folder: VaultFolderHandle) throws -> [VaultFolderEntry] {
    let copy = dup(folder.descriptor)
    guard copy >= 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
    guard let stream = fdopendir(copy) else {
        let code = errno
        close(copy)
        throw POSIXError(POSIXErrorCode(rawValue: code) ?? .EIO)
    }
    defer { closedir(stream) }

    var entries: [VaultFolderEntry] = []
    while true {
        errno = 0
        guard let entry = readdir(stream) else {
            guard errno == 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
            return entries
        }
        let length = Int(entry.pointee.d_namlen)
        let name = withUnsafeBytes(of: entry.pointee.d_name) {
            String(decoding: $0.prefix(length), as: UTF8.self)
        }
        guard name != ".", name != ".." else { continue }
        let info = statVaultEntry(name, in: folder)
        entries.append((
            name: name,
            kind: info.flatMap(componentKind),
            hidden: info.map { $0.st_flags & UInt32(UF_HIDDEN) != 0 } ?? false
        ))
    }
}

private func componentKind(_ info: stat) -> VaultComponentKind? {
    switch info.st_mode & S_IFMT {
    case S_IFDIR: .folder
    case S_IFREG: .file
    default: nil
    }
}
