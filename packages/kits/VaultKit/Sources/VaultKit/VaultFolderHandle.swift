import Foundation

/// An open vault folder descriptor. Every entry below the vault root is
/// opened relative to one of these (`openat`), never by path, so a folder
/// swapped for a link after it was opened cannot redirect what is read
/// through it. The descriptor is closed when the handle is released.
final class VaultFolderHandle {
    let descriptor: Int32

    init(descriptor: Int32) {
        self.descriptor = descriptor
    }

    deinit {
        close(descriptor)
    }
}
