import Foundation

extension ObsidianAdapter {
    /// Verify that an output file target is safe to write.
    ///
    /// The parent-directory containment check (`ensureContainedInVault`) catches
    /// symlinked folders in the path. This final target check guards against a
    /// pre-existing symlinked FILE at the exact export path: an attacker who
    /// pre-places a symlink at `<vault>/Wing/Room/slug.md` pointing outside the
    /// vault root would cause a naive `write(to:atomically:)` to follow the
    /// link and write outside the vault. Calling this before every file write
    /// makes the guard complete.
    ///
    /// If no file exists at `fileURL`, the check is a no-op (the path is fresh).
    /// If a regular file exists, its resolved path is verified against `root`.
    /// If a symlink exists, the write is refused unconditionally.
    static func ensureWritableFileTarget(
        _ fileURL: URL,
        under root: URL
    ) throws {
        let fm = FileManager.default
        guard fm.fileExists(atPath: fileURL.path) else { return }

        let values = try fileURL.resourceValues(forKeys: [.isSymbolicLinkKey, .isRegularFileKey])
        // Reject any pre-existing symlink at the exact output path, regardless
        // of where it points — we never follow a symlink placed at the write target.
        guard values.isSymbolicLink != true else {
            throw VaultKitError.adapterError(
                "vault export path targets a symbolic link")
        }
        // Reject non-regular files (devices, sockets, etc.) for the same reason.
        guard values.isRegularFile == true else {
            throw VaultKitError.adapterError(
                "vault export path targets a non-regular file")
        }
        // Containment double-check: even a regular file must still resolve
        // inside the vault root (defensive, in case the lexical check was wrong).
        try ensureContainedInVault(fileURL, under: root)
    }
}
