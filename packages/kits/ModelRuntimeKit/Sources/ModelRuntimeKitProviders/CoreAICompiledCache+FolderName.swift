#if canImport(Darwin)
import Foundation

extension CoreAICompiledCache {
    public static func cacheFolderName(bundleIdentifier: String? = Bundle.main.bundleIdentifier,
                                       processName: String = ProcessInfo.processInfo.processName) -> String {
        bundleIdentifier ?? processName
    }
}
#endif
