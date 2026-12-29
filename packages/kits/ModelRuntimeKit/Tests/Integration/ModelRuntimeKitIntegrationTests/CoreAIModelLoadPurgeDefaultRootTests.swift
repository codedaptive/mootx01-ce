#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

@Suite("Core AI model load purge on the default root", .serialized, .processQuiet(.exclusive))
struct CoreAIModelLoadPurgeDefaultRootTests {
    @Test("pinned purge reports counts and failures for both clears")
    func purgeRecoveryPinned() async throws {
        let fm = FileManager.default
        let temp = fm.temporaryDirectory.appendingPathComponent("mrk-pinned-purge-\(UUID().uuidString)")
        let asset = temp.appendingPathComponent("model.aimodel")
        let root = CoreAICompiledCache.defaultRoot
        let version = root.appendingPathComponent(CoreAICompiledCache.currentOSVersion)
        let folder = version.appendingPathComponent(CoreAICompiledCache.cacheFolderName())
        let hash = Data(UUID().uuidString.utf8.prefix(32))
        let hex = hash.map { String(format: "%02x", $0) }.joined()
        let entry = folder.appendingPathComponent(hex)
        let created = [folder, version, root].filter { !fm.fileExists(atPath: $0.path) }
        let saved = CoreAIModelLoad.engineGuard
        defer {
            CoreAIModelLoad.engineGuard = saved
            try? fm.removeItem(at: temp)
            try? fm.removeItem(at: entry)
            for directory in created {
                if let contents = try? fm.contentsOfDirectory(atPath: directory.path), contents.isEmpty {
                    try? fm.removeItem(at: directory)
                }
            }
        }
        try fm.createDirectory(at: asset, withIntermediateDirectories: true)
        try hash.write(to: asset.appendingPathComponent("main.hash"))
        try fm.createDirectory(at: entry, withIntermediateDirectories: true)
        CoreAIModelLoad.engineGuard = nil
        let calls = Mutex(0)
        let firstRemoved = Mutex(false)
        let results = await CoreAIModelLoad.$compiledEntryDeleter.withValue({ _ in
            throw CocoaError(.fileWriteNoPermission)
        }) {
            await CoreAIModelLoad.$unitEntryReader.withValue({ _, _ in false }) {
                await ModelCompileAhead.compileUnits(model: "member", units: [.neuralEngine], announce: { _, _ in }) { _ in
                    try await CoreAIModelLoad.load(asset, name: "member", preferring: .neuralEngine,
                                                   recordingIn: ModelPlacements(), rule: .fallBack, gpuFirst: [],
                                                   refusedInProcess: { false }, noteRefusal: {}, cacheRoot: root) { _ in
                        let call = calls.withLock { $0 += 1; return $0 }
                        if call == 2 {
                            firstRemoved.withLock { $0 = !fm.fileExists(atPath: entry.path) }
                            try fm.createDirectory(at: entry, withIntermediateDirectories: true)
                        }
                        throw NSError(domain: "Foundation._GenericObjCError", code: 0)
                    }
                }
            }
        }
        let hashFile = try #require(fm.enumerator(at: asset, includingPropertiesForKeys: nil)?.allObjects
            .compactMap { $0 as? URL }.first { $0.lastPathComponent == "main.hash" })
        let deleteText = CocoaError(.fileWriteNoPermission).localizedDescription
        let failure = "cannot delete the compiled entries of \(hashFile.deletingLastPathComponent().path): \(deleteText)"
        let expected = "purged compiled program: model.aimodel; assets cleared: 1; cleared again: 1; clear failed: \(failure); clear failed again: \(failure)"
        #expect(results == [ModelUnitCompile(model: "member", unit: .neuralEngine, outcome: .failed(expected))])
        #expect(calls.withLock { $0 } == 2)
        #expect(firstRemoved.withLock { $0 })
        #expect(!fm.fileExists(atPath: entry.path))
    }
}
#endif
