#if canImport(OSLog) && canImport(CoreAI)
import Foundation
@testable import CorpusKitProviders
import CorpusKitTestSupport
import ModelRuntimeKitProviders

struct GuardFixture {
    let root: URL
    let asset: URL
    let cacheRoot: URL
    let entry: URL

    init() throws {
        let fm = FileManager.default
        root = TestScratch.directory.appendingPathComponent("engine-guard-\(UUID().uuidString)")
        asset = root.appendingPathComponent("encoder.aimodel")
        try fm.createDirectory(at: asset, withIntermediateDirectories: true)
        let hash = Data((0..<32).map { UInt8(255 - $0) })
        try hash.write(to: asset.appendingPathComponent("main.hash"))
        cacheRoot = root.appendingPathComponent("cache")
        entry = cacheRoot.appendingPathComponent("26B5091g/\(CoreAICompiledCache.cacheFolderName())/"
            + hash.map { String(format: "%02x", $0) }.joined())
        try fm.createDirectory(at: entry, withIntermediateDirectories: true)
    }

    func package(assets names: [String]) throws -> (package: URL, assets: [URL]) {
        let package = root.appendingPathComponent("pkg-" + names.joined(separator: "-"))
        let assets = names.map { package.appendingPathComponent($0) }
        for (index, asset) in assets.enumerated() {
            try FileManager.default.createDirectory(at: asset, withIntermediateDirectories: true)
            try Data((0..<32).map { UInt8($0 + index) }).write(to: asset.appendingPathComponent("main.hash"))
        }
        return (package, assets)
    }
}

final class ScriptedLog: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    let messages: [String]
    init(_ messages: [String]) { self.messages = messages }
    var reads: Int { lock.withLock { count } }
    var reader: CoreAIEngineGuard.LogReader { { _ in self.lock.withLock { self.count += 1 }; return self.messages } }
}

final class PurgeDeleterStand: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [URL] = []
    var calls: [URL] { lock.withLock { recorded } }
    var delete: @Sendable (URL) throws -> Void { { asset in self.lock.withLock { self.recorded.append(asset) } } }
}

let refusedCompile = [
    "/AppleInternal/.../MPSGraphANEUtils.mm:1157: ANE load failed! Error = <private>",
    "/AppleInternal/.../MPSGraphExecutable.mm:5429: Full compile with ANE as preferred device failed. Falling back to full compile on GPU."]
let cleanCompile = ["/AppleInternal/.../MPSGraphANEUtils.mm:1096: ANE Compile cache hit for <private>"]
#endif
