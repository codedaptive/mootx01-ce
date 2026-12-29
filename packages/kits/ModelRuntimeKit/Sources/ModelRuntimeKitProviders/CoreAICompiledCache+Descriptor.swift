#if canImport(Darwin)
import Foundation
import ModelRuntimeKit

extension CoreAICompiledCache {
    public static func entryNames(descriptor: ModelPackageDescriptor) throws -> [String] {
        var names: [String] = []
        for asset in descriptor.assets {
            let file = URL(fileURLWithPath: asset.path)
            guard isMainHash(file) else { continue }
            if let name = try entryName(hashFile: file) { names.append(name) }
        }
        return Array(Set(names)).sorted()
    }
}
#endif
