import Foundation

/// Open the entry `name` in `parent` as `kind`, never following a link.
///
/// This is the one per-component open shared by the import walk and the
/// contained read. A link, live or dangling, comes back as `.link` and
/// nothing is opened through it; an entry of another kind as `.wrongType`.
/// A folder is opened with `O_DIRECTORY | O_NOFOLLOW`; when that fails with
/// `ELOOP` or `ENOTDIR`, an `fstatat` that does not follow links tells a link
/// from a non-folder (nothing is read through that status). A file is opened
/// with `O_NOFOLLOW` (`ELOOP` is a link) and its descriptor's `fstat` decides
/// whether it is regular. `O_NONBLOCK` keeps a FIFO from hanging the open; it
/// does not change how a regular file reads.
///
/// Errors: any other failed open, `fstatat` or `fstat` throws its
/// `POSIXError`, so callers can map `ENOENT` and `EACCES`.
func openVaultComponent(
    _ name: String, in parent: VaultFolderHandle, as kind: VaultComponentKind
) throws -> VaultComponent {
    switch kind {
    case .folder: try openVaultFolder(name, in: parent)
    case .file: try openVaultFile(name, in: parent)
    }
}

private func openVaultFolder(_ name: String, in parent: VaultFolderHandle) throws -> VaultComponent {
    let fd = openat(parent.descriptor, name, O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC)
    if fd >= 0 { return .folder(VaultFolderHandle(descriptor: fd)) }
    let code = errno
    guard code == ELOOP || code == ENOTDIR else { throw posixError(code) }
    guard let info = statVaultEntry(name, in: parent) else { throw posixError(errno) }
    return info.st_mode & S_IFMT == S_IFLNK ? .link : .wrongType
}

private func openVaultFile(_ name: String, in parent: VaultFolderHandle) throws -> VaultComponent {
    let fd = openat(parent.descriptor, name, O_RDONLY | O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC)
    guard fd >= 0 else {
        let code = errno
        if code == ELOOP { return .link }
        throw posixError(code)
    }
    let handle = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
    var info = stat()
    guard fstat(fd, &info) == 0 else { throw posixError(errno) }
    return info.st_mode & S_IFMT == S_IFREG ? .file(handle) : .wrongType
}

private func posixError(_ code: Int32) -> POSIXError {
    POSIXError(POSIXErrorCode(rawValue: code) ?? .EIO)
}
