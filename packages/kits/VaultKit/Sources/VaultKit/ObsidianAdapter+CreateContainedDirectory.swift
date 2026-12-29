import Foundation

// Creates an export folder only after proving that the part of its path which
// already exists resolves inside the vault root. Checking after creation is too
// late: `createDirectory` follows a symlinked ancestor (or a dangling link) and
// makes the missing folders outside the vault before any check can refuse.

extension ObsidianAdapter {
    /// Create `directoryURL` and its missing parents, refusing first when its
    /// deepest existing ancestor resolves outside `root`.
    ///
    /// The ancestor is found by `lstat`, so a symlink counts as existing,
    /// dangling or not. The ancestor and `root` are both resolved with
    /// `realpath(3)`; a dangling link fails to resolve and is refused. A refusal
    /// throws `VaultKitError.adapterError` and creates nothing. After creating,
    /// `ensureContainedInVault` checks the folder again, in case the tree
    /// changed between the check and the create.
    static func createContainedDirectory(_ directoryURL: URL, under root: URL) throws {
        guard let rootReal = realPath(root.path),
              let ancestorReal = realPath(deepestExistingAncestor(of: directoryURL.path)),
              pathIsInsideRoot(ancestorReal, root: rootReal)
        else {
            throw VaultKitError.adapterError(
                "vault export path resolves outside the vault root after symlink expansion")
        }
        try FileManager.default.createDirectory(at: directoryURL, withIntermediateDirectories: true)
        try ensureContainedInVault(directoryURL, under: root)
    }

    /// The longest prefix of the absolute `path` that `lstat` finds; `/` at worst.
    private static func deepestExistingAncestor(of path: String) -> String {
        var info = stat()
        var current = path
        while current != "/", lstat(current, &info) != 0 {
            current = (current as NSString).deletingLastPathComponent
        }
        return current
    }

    /// `path` with every symlink resolved by `realpath(3)`, or `nil` when it
    /// cannot be resolved (a dangling link, a missing component).
    private static func realPath(_ path: String) -> String? {
        guard let resolved = realpath(path, nil) else { return nil }
        defer { free(resolved) }
        return String(cString: resolved)
    }
}
