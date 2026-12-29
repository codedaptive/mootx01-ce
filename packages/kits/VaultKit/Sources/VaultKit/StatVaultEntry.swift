import Foundation

/// The status of the entry `name` in `parent`, links not followed
/// (`fstatat` with `AT_SYMLINK_NOFOLLOW`), or `nil` when it fails, with
/// `errno` left as `fstatat` set it.
func statVaultEntry(_ name: String, in parent: VaultFolderHandle) -> stat? {
    var info = stat()
    return fstatat(parent.descriptor, name, &info, AT_SYMLINK_NOFOLLOW) == 0 ? info : nil
}
