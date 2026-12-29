import Foundation

/// The UTF-8 text of the regular file at `relativePath` inside the vault.
///
/// The path passes `ObsidianAdapter.containedVaultURL` (the lexical gate).
/// Then the vault root is opened (`openVaultRoot`) and each component is
/// opened relative to the folder before it with `openVaultComponent`, which
/// never follows a link: a link at any folder component is refused (as a
/// folder link when `folderLinkStaysInside` finds it names a folder in the
/// vault, else as outside the vault), and a link at the final component, live
/// or dangling, is refused at the open itself. Every folder stays open until the read is done. The
/// bytes come from the file's descriptor, not the path, so nothing swapped in
/// after the opens is read. `O_NONBLOCK` keeps a FIFO from hanging the open.
///
/// `afterOpen` runs once the file is open, before any check of it; it is a
/// hook for the tests that place a swap after the open, and does nothing by
/// default.
///
/// After it, each component is checked again from the root down with an
/// `fstatat` relative to its held parent that does not follow links, against
/// the `fstat` of the folder or file held open: an entry swapped for a link is refused
/// as outside the vault, and one that is gone or is no longer the file or
/// folder that was opened (device and inode) as changed while it was opened.
/// The resident import retries a failed batch.
///
/// Errors: a link at any component ("path contains a folder link" for a folder
/// link that stays inside the vault), a non-regular file (a socket included,
/// which the open itself refuses), a path outside the vault or one that
/// changed while it was opened throw `VaultKitError.adapterError`; a missing
/// root, folder or file throws `CocoaError(.fileReadNoSuchFile)` and text that
/// is not UTF-8 `CocoaError(.fileReadInapplicableStringEncoding)`; a folder
/// component that is not a folder throws `POSIXError(.ENOTDIR)`, any other
/// failed open or status its `POSIXError`, and a read failure is rethrown as
/// it is.
func readContainedVaultFile(
    _ relativePath: String,
    under vaultURL: URL,
    afterOpen: (URL) -> Void = { _ in }
) throws -> String {
    let url = try ObsidianAdapter.containedVaultURL(forRelativePath: relativePath, under: vaultURL)
    // The same per-scalar fields the lexical gate checked: at least one, none
    // empty.
    let names = vaultPathFields(relativePath)

    var parents: [VaultFolderHandle] = []
    var parent = try mapMissing(url) { try openVaultRoot(vaultURL) }
    for (depth, name) in names.dropLast().enumerated() {
        parents.append(parent)
        parent = try openContainedFolder(
            name, in: parent, url: url, parentNames: Array(names[..<depth]), root: parents[0], vaultURL: vaultURL)
    }
    parents.append(parent)
    let handle = try openContainedFile(names[names.count - 1], in: parent, url: url)
    afterOpen(url)

    let identities = try (parents.dropFirst().map(\.descriptor) + [handle.fileDescriptor]).map(descriptorStatus)
    for ((name, held), expected) in zip(zip(names, parents), identities) {
        guard let now = statVaultEntry(name, in: held) else { throw changedWhileOpened }
        guard now.st_mode & S_IFMT != S_IFLNK else { throw outsideVault }
        guard now.st_dev == expected.st_dev, now.st_ino == expected.st_ino else { throw changedWhileOpened }
    }

    guard let text = String(data: try handle.readToEnd() ?? Data(), encoding: .utf8) else {
        throw CocoaError(.fileReadInapplicableStringEncoding, userInfo: [NSFilePathErrorKey: url.path])
    }
    return text
}

private let outsideVault = VaultKitError.adapterError(
    "vault export path resolves outside the vault root after symlink expansion")
private let nonRegularFile = VaultKitError.adapterError("vault export path targets a non-regular file")
private let changedWhileOpened = VaultKitError.adapterError("vault export path changed while it was opened")
private let folderLink = VaultKitError.adapterError("path contains a folder link")

/// The folder `name` in `parent`, held open; a link there is refused as a
/// folder link when it names a folder in the vault, else as outside the vault.
private func openContainedFolder(
    _ name: String, in parent: VaultFolderHandle, url: URL,
    parentNames: [String], root: VaultFolderHandle, vaultURL: URL
) throws -> VaultFolderHandle {
    switch try mapMissing(url, { try openVaultComponent(name, in: parent, as: .folder) }) {
    case .folder(let handle): return handle
    case .link:
        throw folderLinkStaysInside(name, in: parent, parentNames: parentNames, root: root, vaultURL: vaultURL)
            ? folderLink : outsideVault
    case .file, .wrongType: throw POSIXError(.ENOTDIR)
    }
}

/// The regular file `name` in `parent`, held open.
private func openContainedFile(_ name: String, in parent: VaultFolderHandle, url: URL) throws -> FileHandle {
    let component: VaultComponent
    do {
        component = try mapMissing(url) { try openVaultComponent(name, in: parent, as: .file) }
    } catch let error as POSIXError {
        // A socket fails the open (EOPNOTSUPP on macOS); nothing is read
        // through this status, so it opens no race.
        guard let info = statVaultEntry(name, in: parent),
              info.st_mode & S_IFMT != S_IFREG, info.st_mode & S_IFMT != S_IFLNK else { throw error }
        throw nonRegularFile
    }
    switch component {
    case .file(let handle): return handle
    case .link: throw VaultKitError.adapterError("vault export path targets a symbolic link")
    case .folder, .wrongType: throw nonRegularFile
    }
}

/// `body`'s result, with `ENOENT` thrown as the error `String(contentsOf:)`
/// gives for a missing file.
private func mapMissing<T>(_ url: URL, _ body: () throws -> T) throws -> T {
    do {
        return try body()
    } catch let error as POSIXError where error.code == .ENOENT {
        throw CocoaError(.fileReadNoSuchFile, userInfo: [NSFilePathErrorKey: url.path])
    }
}

private func descriptorStatus(_ fd: Int32) throws -> stat {
    var info = stat()
    guard fstat(fd, &info) == 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
    return info
}
