import Foundation

/// Open the vault root folder at `url`.
///
/// Links in the root path itself are followed: the root is the caller's
/// configuration (a temporary vault sits under `/var`, a link to
/// `/private/var`). Everything below it is opened relative to the returned
/// handle with `openVaultComponent`, which never follows a link.
///
/// Errors: a failed open throws its `POSIXError` (`ENOTDIR` when `url` is
/// not a folder).
func openVaultRoot(_ url: URL) throws -> VaultFolderHandle {
    let fd = open(url.path, O_RDONLY | O_DIRECTORY | O_CLOEXEC)
    guard fd >= 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
    return VaultFolderHandle(descriptor: fd)
}
