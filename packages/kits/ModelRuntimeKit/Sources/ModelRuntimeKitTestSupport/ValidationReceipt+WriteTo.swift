import Foundation

extension ValidationReceipt {
    public static func write(_ receipt: [String: Any], to url: URL, outside package: URL) throws -> URL {
        let root = package.standardizedFileURL.resolvingSymlinksInPath()
        let parent = url.deletingLastPathComponent().standardizedFileURL.resolvingSymlinksInPath()
        guard !parent.pathComponents.starts(with: root.pathComponents) else {
            throw CocoaError(.fileWriteNoPermission, userInfo: [NSFilePathErrorKey: url.path])
        }
        try JSONSerialization.data(withJSONObject: receipt, options: [.sortedKeys]).write(to: url, options: .atomic)
        return url
    }
}
