import Foundation

/// The result of opening one vault path component (`openVaultComponent`).
enum VaultComponent {
    /// A real folder, held open.
    case folder(VaultFolderHandle)
    /// A regular file, held open; the handle owns and closes its descriptor.
    case file(FileHandle)
    /// A symbolic link, live or dangling; nothing was opened through it.
    case link
    /// Something other than the expected kind (a file where a folder was
    /// expected, a folder or FIFO where a file was).
    case wrongType
}
