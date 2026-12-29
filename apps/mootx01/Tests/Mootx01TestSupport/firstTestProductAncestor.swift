import Foundation

/// Lives in this module on purpose: `Bundle(for:)` answers for the image that defines the class.
private final class TestProductBundleProbe: NSObject {}

/// Finds a directory beside or above the running test products: the first one `matches` accepts.
///
/// It walks up to 12 levels from the folder holding each of: the process executable, this
/// module's bundle, every loaded bundle and every loaded framework, stopping at the filesystem
/// root. Library code cannot locate files from `#filePath` instead, because library targets are
/// prefix-mapped under `make` and their `#filePath` names no real directory.
public func firstTestProductAncestor(where matches: (URL) -> Bool) -> URL? {
    let roots = [
        URL(fileURLWithPath: CommandLine.arguments[0]),
        Bundle(for: TestProductBundleProbe.self).bundleURL,
    ] + Bundle.allBundles.map(\.bundleURL) + Bundle.allFrameworks.map(\.bundleURL)
    for root in roots {
        var directory = root.resolvingSymlinksInPath().deletingLastPathComponent()
        for _ in 0..<12 {
            if matches(directory) {
                return directory
            }
            let parent = directory.deletingLastPathComponent()
            guard parent.path != directory.path else { break }
            directory = parent
        }
    }
    return nil
}
