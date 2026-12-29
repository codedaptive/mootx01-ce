import Foundation

extension ObsidianAdapter {
    /// Resolve a vault-relative output path to a `URL` that is guaranteed to
    /// stay inside `root`.
    ///
    /// Two-layer check:
    ///   - **Layer 1 — lexical**: every `/`-separated component is validated.
    ///     Absolute-path prefixes (`/`, `~`), Windows separators (`\`), empty
    ///     components (double-slash or leading/trailing slash), current-directory
    ///     (`.`), parent-directory (`..`) components, and a `:` in any component
    ///     are rejected before any filesystem access. A `:` is a Windows drive
    ///     prefix or an NTFS alternate stream, and Obsidian forbids it in note
    ///     names. These checks and the split into components are per Unicode
    ///     scalar (`vaultPathFields`), as in the Rust port, so a combining mark
    ///     glued to `/`, `~`, `\` or `:` cannot hide it.
    ///   - **Layer 2 — canonical**: the assembled URL is standardized via
    ///     `standardizedFileURL` and verified, per Unicode scalar
    ///     (`pathIsInsideRoot`), to lie under the vault root's path, collapsing
    ///     any residual dot sequences the lexical layer missed.
    ///
    /// This is the **single containment gate** for all export write paths —
    /// note files and index files both pass through here. Paired with
    /// `ensureContainedInVault` (the symlink layer) for defense-in-depth.
    static func containedVaultURL(
        forRelativePath relativePath: String,
        under root: URL
    ) throws -> URL {
        guard !relativePath.isEmpty,
              relativePath.unicodeScalars.first != "/",
              relativePath.unicodeScalars.first != "~",
              !relativePath.unicodeScalars.contains("\\") else {
            throw VaultKitError.adapterError(
                "vault export path rejected — absolute or malformed: '\(relativePath)'")
        }
        // Split on "/" per Unicode scalar, preserving empty fields so
        // leading/trailing/double slashes produce empty strings that the guard
        // below catches.
        let components = vaultPathFields(relativePath)
        guard components.allSatisfy({ !$0.isEmpty && $0 != "." && $0 != ".." }) else {
            throw VaultKitError.adapterError(
                "vault export path contains a forbidden component: '\(relativePath)'")
        }
        guard !components.contains(where: { $0.unicodeScalars.contains(":") }) else {
            throw VaultKitError.adapterError(
                "vault export path component must not contain ':': '\(relativePath)'")
        }
        // Build URL component-by-component to avoid appendingPathComponent's
        // special handling of leading "/" or "~" in the path string.
        let rootStd = root.standardizedFileURL
        var url = rootStd
        for component in components {
            url.appendPathComponent(component, isDirectory: false)
        }
        // Layer 2: standardize and verify the assembled URL stays inside root.
        let candidate = url.standardizedFileURL
        guard pathIsInsideRoot(candidate.path, root: rootStd.path) else {
            throw VaultKitError.adapterError(
                "vault export path escapes the vault root: '\(relativePath)'")
        }
        return candidate
    }
}
