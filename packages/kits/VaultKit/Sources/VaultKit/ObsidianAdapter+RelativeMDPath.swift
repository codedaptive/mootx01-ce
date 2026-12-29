import Foundation

extension ObsidianAdapter {
    /// Compute the relative path from a source folder to a target vault path.
    ///
    /// Both paths use forward slashes and are vault-relative.
    /// When sourceFolder is empty (root-level note), the relative path equals
    /// the target path. Otherwise we compute a `../`-prefixed relative path
    /// climbing from source to a common ancestor, then descending to target.
    static func relativeMDPath(from sourceFolder: String, to targetPath: String) -> String {
        if sourceFolder.isEmpty {
            // Source is at vault root — target path IS the relative path.
            return targetPath
        }

        let sourceParts = sourceFolder.split(separator: "/").map(String.init)
        let targetParts = targetPath.split(separator: "/").map(String.init)

        // Find common prefix depth.
        var commonDepth = 0
        while commonDepth < sourceParts.count && commonDepth < targetParts.count
              && sourceParts[commonDepth] == targetParts[commonDepth] {
            commonDepth += 1
        }

        // Climb from source to the common ancestor.
        let upCount = sourceParts.count - commonDepth
        let downParts = Array(targetParts[commonDepth...])

        var components: [String] = Array(repeating: "..", count: upCount)
        components.append(contentsOf: downParts)
        return components.joined(separator: "/")
    }
}
