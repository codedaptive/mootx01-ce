#if os(macOS) && canImport(CoreAI)
import Foundation

extension CoreAITinyPackage {
    public static func precision(setting: String?, assetURL: URL) -> String? {
        if let setting { return precisions.contains(setting) ? setting : nil }
        return assetURL.deletingPathExtension().lastPathComponent.split(separator: "-").map(String.init)
            .last { precisions.contains($0) }
    }
}
#endif
