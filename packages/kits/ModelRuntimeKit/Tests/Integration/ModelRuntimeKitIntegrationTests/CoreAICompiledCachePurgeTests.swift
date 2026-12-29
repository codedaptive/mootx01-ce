#if canImport(Darwin)
import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKitProviders

extension CoreAICompiledCacheTests {
    @Test("purgeCounted on a scratch root clears only its entries, counts them and calls no deleter")
    func purgeCountedScratchRoot() throws {
        let fm = FileManager.default, seeded = try CompiledCacheFixture.seed()
        defer { try? fm.removeItem(at: seeded.root) }
        let folder = "mrk-purge-test-\(UUID().uuidString)"
        let versions = ["25B7", "25C1"]
        let entries = try versions.map { try CompiledCacheFixture.makeEntry(seeded.cache, "\($0)/\(folder)/\(CompiledCacheFixture.hex)") }
        let outside = try CompiledCacheFixture.makeEntry(seeded.root, "outside/25B7/\(folder)/\(CompiledCacheFixture.hex)")
        let deletions = Deletions(fails: false)
        let counted = try CoreAICompiledCache.purgeCounted(package: seeded.package, root: seeded.cache,
                                                           folderName: folder, deleting: deletions.delete)
        #expect(counted.assets.map(\.standardizedFileURL) == [seeded.asset.standardizedFileURL])
        #expect(counted.entries == 2)
        #expect(counted.failure == nil)
        #expect(deletions.paths.isEmpty)
        #expect(entries.allSatisfy { !fm.fileExists(atPath: $0.path) })
        #expect(fm.fileExists(atPath: outside.path))
    }

    @Test("purge on a scratch root returns the package's asset directories and clears only its entries")
    func purgeScratchRoot() throws {
        let fm = FileManager.default, seeded = try CompiledCacheFixture.seed()
        defer { try? fm.removeItem(at: seeded.root) }
        let folder = "mrk-purge-test-\(UUID().uuidString)"
        let versions = ["25B7", "25C1"]
        let entries = try versions.map { try CompiledCacheFixture.makeEntry(seeded.cache, "\($0)/\(folder)/\(CompiledCacheFixture.hex)") }
        let outside = try CompiledCacheFixture.makeEntry(seeded.root, "outside/25B7/\(folder)/\(CompiledCacheFixture.hex)")
        let deletions = Deletions(fails: false)
        let assets = try CoreAICompiledCache.purge(package: seeded.package, root: seeded.cache,
                                                  folderName: folder, deleting: deletions.delete)
        #expect(assets.map(\.standardizedFileURL) == [seeded.asset.standardizedFileURL])
        #expect(entries.allSatisfy { !fm.fileExists(atPath: $0.path) })
        #expect(fm.fileExists(atPath: outside.path))
        #expect(deletions.paths.isEmpty)
    }

    @Test("purge rethrows the removal permission failure on a scratch root")
    func purgeRethrowsRemovalFailure() throws {
        let fm = FileManager.default, seeded = try CompiledCacheFixture.seed()
        defer { try? fm.removeItem(at: seeded.root) }
        let entry = try CompiledCacheFixture.makeEntry(seeded.cache, "25B7/mootai/\(CompiledCacheFixture.hex)")
        let locked = entry.deletingLastPathComponent()
        try fm.setAttributes([.posixPermissions: 0o555], ofItemAtPath: locked.path)
        defer { try? fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: locked.path) }
        let error = try #require(throws: CocoaError.self) {
            try CoreAICompiledCache.purge(package: seeded.package, root: seeded.cache,
                                          folderName: "mootai", deleting: Deletions(fails: false).delete)
        }
        #expect(error.code == .fileWriteNoPermission)
    }
}
#endif
