import Foundation

extension ObsidianAdapter {
    /// Compute the vault-relative path string for a standard-md link:
    /// `[alias](relpath.md)`.
    ///
    /// Strategy:
    /// 1. Look up the target name in the key map to find its `stableSourceKey`.
    /// 2. Compute the path from `sourceKey`'s folder to `targetKey + ".md"`.
    /// 3. If the target cannot be resolved, fall back to `slug(target).md` in
    ///    the same folder — never a dangling `[[ ]]`.
    static func resolveStandardMDLink(
        from sourceKey: String,
        link: WikiLink,
        keyByName: [String: String]
    ) -> String {
        let targetName = link.target
        let targetKey = keyByName[targetName] ?? slug(targetName)
        let targetPath = targetKey + ".md"

        // Compute relative path from source folder to target path.
        let sourceFolder = (sourceKey as NSString).deletingLastPathComponent
        return relativeMDPath(from: sourceFolder, to: targetPath)
    }

    /// A minimal slug for unresolved link targets.
    private static func slug(_ s: String) -> String {
        s.lowercased()
            .replacingOccurrences(of: " ", with: "-")
            .filter { $0.isLetter || $0.isNumber || $0 == "-" || $0 == "_" }
    }
}
