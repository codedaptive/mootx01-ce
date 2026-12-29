import Foundation

extension ObsidianAdapter {
    /// Verify that `directoryURL` resolves inside `root` after following real
    /// filesystem symlinks.
    ///
    /// `directoryURL` must already exist: `resolvingSymlinksInPath` only
    /// resolves the symlinks of a path that exists. This is part of the
    /// **symlink layer** of the two-layer containment check:
    /// `containedVaultURL` is purely lexical; this function catches
    /// pre-existing symlinks in the vault tree that could redirect an
    /// otherwise-valid relative path outside the vault root.
    /// `createContainedDirectory` checks a folder before creating it and calls
    /// this once it exists.
    static func ensureContainedInVault(
        _ directoryURL: URL,
        under root: URL
    ) throws {
        // resolvingSymlinksInPath follows real filesystem symlinks (unlike
        // standardizedFileURL, which is purely lexical). The result is the
        // physical path on disk.
        let rootResolved = root.resolvingSymlinksInPath().standardizedFileURL.path
        let dirResolved  = directoryURL.resolvingSymlinksInPath().standardizedFileURL.path
        guard pathIsInsideRoot(dirResolved, root: rootResolved) else {
            throw VaultKitError.adapterError(
                "vault export path resolves outside the vault root after symlink expansion")
        }
    }
}
