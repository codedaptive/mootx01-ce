#if canImport(Darwin)
import Darwin
import Foundation
import ModelRuntimeKit

extension CoreAICompiledCache {
    public static var currentOSVersion: String {
        var size = 0
        guard sysctlbyname("kern.osversion", nil, &size, nil, 0) == 0 else { return "" }
        var buffer = [CChar](repeating: 0, count: size)
        guard sysctlbyname("kern.osversion", &buffer, &size, nil, 0) == 0 else { return "" }
        return String(decoding: buffer.prefix { $0 != 0 }.map { UInt8(bitPattern: $0) }, as: UTF8.self)
    }

    public static func entry(asset: URL, root: URL = defaultRoot, osVersion: String = currentOSVersion,
                             folderName: String = cacheFolderName(),
                             readsEntry: (URL) throws -> Bool) -> ModelCompiledEntry {
        let name: String?
        do { name = try entryName(hashFile: asset.appendingPathComponent("main.hash")) } catch { return .unreadable }
        guard let name else { return .unreadable }
        let path = root.appendingPathComponent(osVersion).appendingPathComponent(folderName).appendingPathComponent(name)
        do {
            guard try isRealDirectory(path) else { return .missing }
        } catch {
            return .unreadable
        }
        do { return try readsEntry(asset) ? .inPlace : .missing } catch { return .missing }
    }
}
#endif
