// Fixtures for the community resident frozen-refusal integration test.
#if os(macOS)
import Foundation
import Testing

final class FrozenRefusalBundleMarker {}

struct FrozenFile: Equatable {
    let bytes: Data?
    let modified: Date
}

func frozenTree(_ root: URL) throws -> [String: FrozenFile] {
    let keys: [URLResourceKey] = [.isRegularFileKey, .contentModificationDateKey]
    let entries = try #require(FileManager.default.enumerator(at: root, includingPropertiesForKeys: keys))
    var result: [String: FrozenFile] = [:]
    for case let url as URL in entries {
        let values = try url.resourceValues(forKeys: Set(keys))
        result[String(url.path.dropFirst(root.path.count + 1))] = FrozenFile(
            bytes: values.isRegularFile == true ? try Data(contentsOf: url) : nil,
            modified: try #require(values.contentModificationDate))
    }
    return result
}
#endif
