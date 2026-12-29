import Foundation

/// One entry of a listed vault folder.
///
/// `kind` is `.folder` for a real folder, `.file` for a regular file, and
/// `nil` for a link or anything else (a FIFO, a socket, an entry that
/// vanished before its status was read). `hidden` is the `UF_HIDDEN` flag,
/// which the walk skips as `FileManager`'s `.skipsHiddenFiles` does.
typealias VaultFolderEntry = (name: String, kind: VaultComponentKind?, hidden: Bool)
