#if os(macOS) && canImport(CoreAI)
import CorpusKitProviders
import CryptoKit
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import MootProductIdentity

extension ProcessModelRuntime {
    static func files(in root: URL, namePrefix: String) throws -> [ModelAsset] {
        var traversalFailed = false
        guard root.isFileURL, let enumerator = FileManager.default.enumerator(at: root,
            includingPropertiesForKeys: [.isRegularFileKey, .isSymbolicLinkKey],
            options: [], errorHandler: { _, _ in traversalFailed = true; return false }) else {
            throw RuntimeFailure.assetMismatch
        }
        var assets: [ModelAsset] = []
        for case let url as URL in enumerator {
            let values = try url.resourceValues(forKeys: [.isRegularFileKey, .isSymbolicLinkKey])
            guard values.isSymbolicLink != true else { throw RuntimeFailure.assetMismatch }
            if values.isRegularFile == true {
                // The enumerator may report a symlinked root by its target
                // (`/var` as `/private/var`), so the member's name is taken
                // relative to the resolved root, not by the root's length.
                let base = root.resolvingSymlinksInPath().path + "/"
                let member = url.resolvingSymlinksInPath().path
                guard member.hasPrefix(base) else { throw RuntimeFailure.assetMismatch }
                assets.append(try file(url, name: namePrefix + String(member.dropFirst(base.count))))
            }
        }
        guard !traversalFailed, !assets.isEmpty else { throw RuntimeFailure.assetMismatch }
        return assets.sorted { $0.name < $1.name }
    }

    static func file(_ url: URL, name: String) throws -> ModelAsset {
        guard url.isFileURL, let handle = FileHandle(forReadingAtPath: url.path) else {
            throw RuntimeFailure.assetMismatch
        }
        defer { try? handle.close() }
        var hash = SHA256(); var count: Int64 = 0
        while true {
            // Each chunk is read and hashed inside its own autorelease pool: FileHandle hands the bytes back as an
            // autoreleased object, and with no pool to drain them on an async path every chunk of every file stayed
            // resident until the call returned, so hashing a package cost its whole size in memory.
            let done = try autoreleasepool { () throws -> Bool in
                let chunk = try handle.read(upToCount: 1 << 20) ?? Data()
                if chunk.isEmpty { return true }
                count += Int64(chunk.count)
                hash.update(data: chunk)
                return false
            }
            if done { break }
        }
        return ModelAsset(name: name, path: url.path,
            sha256: hash.finalize().map { String(format: "%02x", $0) }.joined(), bytes: count)
    }
}
#endif
