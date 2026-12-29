import Foundation

extension Installer {
    public static func removePlacedBinary(installTree: URL) throws -> [URL] {
        let fm = FileManager.default
        let home = installTree.deletingLastPathComponent()
        var leftDirectories: [URL] = []
        for link in [MootPaths.binarySymlinkURL(homeDirectory: home), MootPaths.mgrSymlinkURL(homeDirectory: home)] {
            guard let type = try? fm.attributesOfItem(atPath: link.path)[.type] as? FileAttributeType else { continue }
            if type == .typeDirectory {
                leftDirectories.append(link)
            } else {
                try fm.removeItem(at: link)
            }
        }
        if fm.fileExists(atPath: installTree.path) {
            try fm.removeItem(at: installTree)
        }
        return leftDirectories
    }
}
